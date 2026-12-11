use crate::{
    domain::{Outcome, Profile},
    movement::{ActivationPlan, Continuous, Step},
};
use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU8, Ordering},
        Arc, Mutex, MutexGuard,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

mod windows_input;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Phase {
    Active = 0,
    Paused = 1,
    Blocked = 2,
}

impl Phase {
    fn from_atomic(value: &AtomicU8) -> Self {
        match value.load(Ordering::Acquire) {
            0 => Self::Active,
            1 => Self::Paused,
            _ => Self::Blocked,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    profile_id: i64,
    variant: String,
    profile_name: String,
    phase: Phase,
    initial: bool,
}

#[derive(Default)]
pub struct Control(Mutex<Option<Worker>>);

impl Control {
    fn slot(&self) -> Outcome<MutexGuard<'_, Option<Worker>>> {
        self.0
            .lock()
            .map_err(|_| "El control del mouse no está disponible.".into())
    }

    pub fn status(&self) -> Outcome<Option<Status>> {
        Ok(self.slot()?.as_ref().map(Worker::status))
    }

    pub fn toggle_in_manager(&self) -> Outcome<()> {
        if let Some(worker) = self.slot()?.as_ref() {
            worker.toggle.fetch_xor(true, Ordering::AcqRel);
            worker.thread.thread().unpark();
        }
        Ok(())
    }

    pub fn activate(&self, profile: Profile, plan: ActivationPlan) -> Outcome<Status> {
        let mut slot = self.slot()?;
        if let Some(worker) = slot.take() {
            worker.stop();
        }
        let running = Worker::start(profile, plan)?;
        let status = running.status();
        *slot = Some(running);
        Ok(status)
    }

    pub fn stop(&self, only_profile: Option<i64>) -> Outcome<()> {
        let mut slot = self.slot()?;
        if slot
            .as_ref()
            .is_some_and(|worker| only_profile.is_none_or(|id| id == worker.profile.id))
        {
            if let Some(worker) = slot.take() {
                worker.stop();
            }
        }
        Ok(())
    }
}

struct Worker {
    profile: Profile,
    initial: bool,
    stop: Arc<AtomicBool>,
    toggle: Arc<AtomicBool>,
    phase: Arc<AtomicU8>,
    thread: JoinHandle<()>,
}

impl Worker {
    fn start(profile: Profile, plan: ActivationPlan) -> Outcome<Self> {
        let ActivationPlan {
            steps,
            continuous,
            initial,
        } = plan;
        let stop = Arc::new(AtomicBool::new(false));
        let toggle = Arc::new(AtomicBool::new(false));
        let phase = Arc::new(AtomicU8::new(Phase::Active as u8));
        let stop_signal = Arc::clone(&stop);
        let toggle_signal = Arc::clone(&toggle);
        let phase_signal = Arc::clone(&phase);
        let thread = thread::Builder::new()
            .name("control-del-mouse".into())
            .spawn(move || {
                let started = Instant::now();
                let mut input = windows_input::Input::default();
                let mut session = Session::new(input.sample(), continuous);
                while !stop_signal.load(Ordering::Acquire) {
                    let sample = input.sample();
                    if toggle_signal.swap(false, Ordering::AcqRel) {
                        session.toggle();
                    }
                    let now = started.elapsed().as_millis() as u64;
                    let motion = session.tick(sample, now, &steps);
                    phase_signal.store(session.phase() as u8, Ordering::Release);
                    if let Some(motion) = motion {
                        if stop_signal.load(Ordering::Acquire) {
                            break;
                        }
                        if !input.move_mouse(motion) {
                            phase_signal.store(Phase::Blocked as u8, Ordering::Release);
                            break;
                        }
                    }
                    thread::park_timeout(Duration::from_millis(session.sleep_ms(now, &steps)));
                }
            })
            .map_err(|err| format!("No se pudo iniciar el control del mouse. {err}"))?;
        Ok(Self {
            profile,
            initial,
            stop,
            toggle,
            phase,
            thread,
        })
    }

    fn status(&self) -> Status {
        Status {
            profile_id: self.profile.id,
            variant: self.profile.variant.clone(),
            profile_name: self.profile.name.clone(),
            phase: Phase::from_atomic(&self.phase),
            initial: self.initial,
        }
    }

    fn stop(self) {
        self.stop.store(true, Ordering::Release);
        self.thread.thread().unpark();
        let _ = self.thread.join();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Game(usize),
    Manager,
    Other,
}

#[derive(Clone, Copy)]
struct Sample {
    left: bool,
    right: bool,
    scroll_lock: bool,
    focus: Focus,
}

impl Sample {
    fn both_buttons(self) -> bool {
        self.left && self.right
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Motion {
    window: usize,
    dy: i32,
}

struct Press {
    window: usize,
    since: u64,
    step: usize,
    next_ms: u64,
    remainder: u16,
}

struct Session {
    previous: Sample,
    enabled: bool,
    press: Option<Press>,
    continuous: Option<Continuous>,
}

impl Session {
    fn new(initial: Sample, continuous: Option<Continuous>) -> Self {
        Self {
            previous: initial,
            enabled: true,
            press: None,
            continuous,
        }
    }

    fn phase(&self) -> Phase {
        if self.enabled {
            Phase::Active
        } else {
            Phase::Paused
        }
    }

    fn toggle(&mut self) {
        self.enabled = !self.enabled;
        self.press = None;
    }

    fn tick(&mut self, sample: Sample, now: u64, steps: &[Step]) -> Option<Motion> {
        let previous = std::mem::replace(&mut self.previous, sample);
        if sample.scroll_lock
            && !previous.scroll_lock
            && matches!(sample.focus, Focus::Game(_) | Focus::Manager)
        {
            self.toggle();
        }
        let Focus::Game(window) = sample.focus else {
            self.press = None;
            return None;
        };
        if !sample.both_buttons() || !self.enabled {
            self.press = None;
            return None;
        }
        if !previous.both_buttons() {
            self.press = Some(Press {
                window,
                since: now,
                step: 0,
                next_ms: now,
                remainder: 50,
            });
        }
        let active = self.press.as_mut()?;
        if active.window != window {
            self.press = None;
            return None;
        }
        if let Some(continuous) = self.continuous {
            if now < active.next_ms {
                return None;
            }
            let period = u64::from(continuous.interval_ms);
            // Mantener la cadencia sin acumular movimientos después de un retraso de Windows.
            active.next_ms = now + period - (now - active.next_ms) % period;
            let counts = continuous.dy_hundredths + active.remainder;
            active.remainder = counts % 100;
            return (counts >= 100).then_some(Motion {
                window,
                dy: i32::from(counts / 100),
            });
        }
        let step = steps.get(active.step)?;
        if now < active.since + u64::from(step.ms) {
            return None;
        }
        active.step += 1;
        if step.dy <= 0 {
            return None;
        }
        Some(Motion {
            window,
            dy: step.dy,
        })
    }

    fn sleep_ms(&self, now: u64, steps: &[Step]) -> u64 {
        self.press
            .as_ref()
            .and_then(|active| {
                let due = if self.continuous.is_some() {
                    active.next_ms
                } else {
                    active.since + u64::from(steps.get(active.step)?.ms)
                };
                Some(due.saturating_sub(now).clamp(1, 8))
            })
            .unwrap_or(8)
    }
}

#[cfg(test)]
mod tests;
