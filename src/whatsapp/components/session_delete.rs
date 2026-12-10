use std::{fs, io::Error};

pub fn delete_session() -> Result<(), Error> {
    let db_path = "whatsapp.db";

    for suffix in ["", "-wal", "-shm"] {
        let path = format!("{db_path}{suffix}");

        match fs::remove_file(&path) {
            Ok(()) => println!("Removed {path}"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
