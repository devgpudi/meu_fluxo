const NOTIFICATION_SOUND: &[u8] = include_bytes!("../assets/notification.wav");

/// Reproduz o aviso sonoro suave usado nas notificações de vencimento.
pub fn play_notification_chime() {
    platform::play_notification_chime();
}

#[cfg(target_os = "windows")]
mod platform {
    use std::ffi::c_void;
    use std::ptr;

    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundW(psz_sound: *const u16, hmod: *mut c_void, fdw_sound: u32) -> i32;
    }

    const SND_ASYNC: u32 = 0x0001;
    const SND_NODEFAULT: u32 = 0x0002;
    const SND_MEMORY: u32 = 0x0004;

    pub fn play_notification_chime() {
        // O WAV fica em memória estática, válido durante a reprodução assíncrona.
        let played = unsafe {
            PlaySoundW(
                super::NOTIFICATION_SOUND.as_ptr().cast(),
                ptr::null_mut(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            )
        };
        if played == 0 {
            eprintln!("Não foi possível reproduzir o som da notificação.");
        }
    }
}

#[cfg(any(target_os = "macos", all(unix, not(target_os = "macos"))))]
mod platform {
    use std::fs;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};

    fn sound_file_path() -> Option<PathBuf> {
        let path = std::env::temp_dir().join("meu-fluxo-notificacao.wav");
        let up_to_date = fs::read(&path)
            .map(|existing| existing == super::NOTIFICATION_SOUND)
            .unwrap_or(false);
        if !up_to_date {
            fs::write(&path, super::NOTIFICATION_SOUND).ok()?;
        }
        Some(path)
    }

    fn detach(mut child: Child) {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }

    fn spawn_player(program: &str, args: &[&str], path: &str) -> bool {
        match Command::new(program)
            .args(args)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => {
                detach(child);
                true
            }
            Err(_) => false,
        }
    }

    #[cfg(target_os = "macos")]
    pub fn play_notification_chime() {
        let Some(path) = sound_file_path() else {
            return;
        };
        let path = path.to_string_lossy();
        if !spawn_player("afplay", &[], &path) {
            eprintln!("Não foi possível reproduzir o som da notificação.");
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    pub fn play_notification_chime() {
        let Some(path) = sound_file_path() else {
            return;
        };
        let path = path.to_string_lossy();
        let players: [(&str, &[&str]); 3] = [
            ("canberra-gtk-play", &["-f"]),
            ("paplay", &[]),
            ("aplay", &["-q"]),
        ];
        for (program, args) in players {
            if spawn_player(program, args, &path) {
                return;
            }
        }
        eprintln!("Não foi possível reproduzir o som da notificação: nenhum reprodutor de áudio encontrado.");
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
mod platform {
    pub fn play_notification_chime() {}
}
