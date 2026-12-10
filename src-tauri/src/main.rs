// Evita abrir um console junto da janela no Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cais_messenger_lib::run()
}
