use std::{collections::HashMap, process::Child, sync::Mutex};

#[derive(Default)]
pub struct AppState {
    /// Impedisce due installazioni contemporanee che potrebbero scegliere
    /// le stesse porte o le stesse cartelle.
    pub installation_lock: Mutex<()>,

    /// Processi FXServer avviati da questa istanza dell'applicazione.
    pub processes: Mutex<HashMap<String, Child>>,
}
