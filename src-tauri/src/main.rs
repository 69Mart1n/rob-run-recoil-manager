#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod control;
mod domain;
mod lua;
mod movement;
mod storage;

fn main() {
    commands::run();
}
