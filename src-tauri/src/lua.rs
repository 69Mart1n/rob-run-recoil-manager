use crate::{
    domain::{Outcome, Profile, Settings},
    movement,
};
use serde::Deserialize;
use std::fmt::Write;

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Trigger {
    Mouse4,
    Mouse5,
    ScrollLock,
    #[default]
    CapsLock,
    NumLock,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Options {
    pub trigger: Trigger,
    pub require_ads: bool,
}

pub fn validate(code: &str) -> Outcome<()> {
    mlua::Lua::new()
        .load(code)
        .set_name("perfil.lua")
        .into_function()
        .map(|_| ())
        .map_err(|error| format!("Lua 5.4 detectó un error de sintaxis. {error}"))
}

const CALLBACKS: &str = r#"
local enabled = false

local function IsEnabled()
    if lock_key then
        return IsKeyLockOn(lock_key)
    end
    return enabled
end

local function ShouldMove()
    return IsEnabled() and IsMouseButtonPressed(1)
        and (not require_ads or IsMouseButtonPressed(3))
end

function OnEvent(event, arg)
    if event == "PROFILE_ACTIVATED" then
        enabled = false
        EnablePrimaryMouseButtonEvents(true)
    elseif event == "PROFILE_DEACTIVATED" then
        enabled = false
        EnablePrimaryMouseButtonEvents(false)
    elseif event == "MOUSE_BUTTON_PRESSED" then
        if arg == toggle_button then
            enabled = not enabled
            OutputLogMessage("Compensacion: %s\n", enabled and "activada" or "desactivada")
        elseif arg == 1 and ShouldMove() then
            local start = GetRunningTime()
            for i = 1, #steps do
                local step = steps[i]
                local remaining = step[1] - (GetRunningTime() - start)
                if remaining > 0 then Sleep(remaining) end
                if not ShouldMove() then return end
                if step[2] ~= 0 or step[3] ~= 0 then
                    MoveMouseRelative(step[2], step[3])
                end
            end
        end
    end
end
"#;

pub fn generate(profile: &Profile, settings: &Settings, options: &Options) -> Outcome<String> {
    let steps = movement::compile(profile, settings)?;
    let (button, key) = match options.trigger {
        Trigger::Mouse4 => ("4", "nil"),
        Trigger::Mouse5 => ("5", "nil"),
        Trigger::ScrollLock => ("nil", "\"scrolllock\""),
        Trigger::CapsLock => ("nil", "\"capslock\""),
        Trigger::NumLock => ("nil", "\"numlock\""),
    };

    let mut script = format!(
        "-- SixNine NoReoil | {} | {}\n-- {} DPI | {} Hz | sensibilidad {} | ADS {} | {} %\n\
         local toggle_button = {button}\nlocal lock_key = {key}\nlocal require_ads = {}\n\
         local steps = {{\n",
        profile.variant,
        profile.name,
        settings.dpi,
        settings.polling_hz,
        settings.sensitivity,
        settings.ads,
        profile.intensity,
        options.require_ads
    );
    for step in steps {
        writeln!(script, "    {{{}, {}, {}}},", step.ms, step.dx, step.dy)
            .expect("Escribir en String es infalible");
    }
    script.push_str("}\n");
    script.push_str(CALLBACKS);
    validate(&script)?;
    Ok(script)
}

#[cfg(test)]
mod tests;
