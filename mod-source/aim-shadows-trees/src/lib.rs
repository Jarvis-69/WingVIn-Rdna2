//! Six fixes for WingVIn, taken from other ports of the title, each with a switch in the pause menu
//! (WingVIn > Mods). They change the title's code before it runs, so a switch counts from the next start. The last two
//! are always in place and can be changed while playing: how far out things keep their finer models, and the textures of
//! what one drives past fast.
//!
//! Every place is compared with what the title 1.0.2.1 has before it is changed. One that differs, after an update of
//! the title or because WingVIn has come to change it itself, leaves that fix out and says so in the mod's log.

mod aim;
mod distance;
mod shadows;
mod speed;
mod textures;
mod trees;

use pengvin_mod::{Host, LogLevel, NativeMod, declare_mod};

/// The executable of the title 1.0.2.1, by its header.
const TITLE: (u32, u32) = (0x6AF7_83D4, 0xB06_D000);

struct Fix {
    key: &'static str,
    label: &'static str,
    description: &'static str,
    place: fn(&Host) -> Result<(), String>,
}

const FIXES: [Fix; 4] = [
    Fix {
        key: "aim",
        label: "Smooth aiming",
        description: "Taking aim no longer loads the whole scene in finer detail at once. \
                      Through a scope, far objects may be simpler. \
                      Takes effect at the next start.",
        place: aim::place,
    },
    Fix {
        key: "shadows",
        label: "Fence and palm shadows",
        description: "These shadows stay smooth while the camera moves, instead of breaking up into dots. \
                      Takes effect at the next start.",
        place: shadows::place,
    },
    Fix {
        key: "trees",
        label: "Smoother tree transitions",
        description: "A far tree turns into its detailed model over 10 metres instead of 5. \
                      Takes effect at the next start.",
        place: trees::place,
    },
    Fix {
        key: "textures",
        label: "Textures for the size shown",
        description: "With an upscaler, textures are loaded for the size of the screen, not for the smaller picture \
                      the upscaler starts from. Takes more card memory, and less again as the card fills up. \
                      Takes effect at the next start.",
        place: textures::place,
    },
];

/// The ones that can be changed while playing: what puts them in the menu, and what places them.
type Live = (&'static str, fn(&Host), fn(&Host) -> Result<(), String>);
const LIVE: [Live; 2] = [
    ("distance", distance::settings, distance::place),
    ("speed", speed::settings, speed::place),
];

struct Fixes;

impl NativeMod for Fixes {
    fn init(host: Host) -> Result<Self, String> {
        let settings = host.config();
        let title = (host.title_timestamp(), host.title_image_size());
        if title != TITLE {
            return Err(format!("this mod is made for title 1.0.2.1: nothing is changed (title {title:x?})"));
        }
        for fix in &FIXES {
            let on = settings
                .register_bool(fix.key, fix.label, fix.description, true, None, 0)
                .is_none_or(|id| settings.get_bool(id));
            let (level, state) = match on.then(|| (fix.place)(&host)) {
                None => (LogLevel::Info, "off".to_owned()),
                Some(Ok(())) => (LogLevel::Info, "in place".to_owned()),
                Some(Err(why)) => (LogLevel::Warn, format!("left as in the title: {why}")),
            };
            host.log(level, &format!("{}: {state}", fix.key));
        }
        for (name, settings, place) in LIVE {
            settings(&host);
            match place(&host) {
                Ok(()) => host.log(LogLevel::Info, &format!("{name}: in place")),
                Err(why) => host.log(LogLevel::Warn, &format!("{name}: left as in the title: {why}")),
            }
        }
        Ok(Self)
    }

    fn shutdown(&self) {
        textures::stop();
    }
}

declare_mod!(Fixes);

/// The player's own copy of the title, read and never run, and memory for tests.
#[cfg(test)]
mod title_copy {
    use std::sync::OnceLock;

    fn word(b: &[u8], at: usize) -> usize {
        u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
    }

    /// The executable's sections where Windows would put them; `None`, said aloud, without the title.
    pub fn read() -> Option<&'static [u8]> {
        static TITLE: OnceLock<Option<Vec<u8>>> = OnceLock::new();
        TITLE
            .get_or_init(|| {
                let Ok(exe) = std::env::var("GTA_EXE") else {
                    eprintln!("GTA_EXE names no title: not compared");
                    return None;
                };
                let Ok(file) = std::fs::read(&exe) else {
                    eprintln!("no title at {exe}: not compared");
                    return None;
                };
                let pe = word(&file, 0x3C);
                let sections = word(&file, pe + 6) & 0xFFFF;
                let first = pe + 24 + (word(&file, pe + 20) & 0xFFFF);
                assert_eq!((word(&file, pe + 8) as u32, word(&file, pe + 24 + 56) as u32), super::TITLE);
                let mut image = vec![0; word(&file, pe + 24 + 56)];
                for at in (0..sections).map(|s| first + s * 40) {
                    let (rva, len, from) = (word(&file, at + 12), word(&file, at + 16), word(&file, at + 20));
                    let len = len.min(image.len() - rva);
                    image[rva..rva + len].copy_from_slice(&file[from..from + len]);
                }
                Some(image)
            })
            .as_deref()
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(at: usize, bytes: usize, how: u32, protect: u32) -> usize;
    }

    /// `bytes` of address space, never given back.
    pub fn reserve(bytes: usize) -> usize {
        // SAFETY: a new reservation, at a place Windows picks.
        let at = unsafe { VirtualAlloc(0, bytes, 0x2000, 0x40) };
        assert_ne!(at, 0);
        at
    }

    /// The title's program in memory where it can run, for a test to call single functions of it: those that need nothing
    /// but their arguments, the program's own numbers and the few bytes of a thread's data that [`Running::run`] has.
    pub struct Running {
        pub base: usize,
        /// A thread's data, all noughts but the mark that it is set up, and a list that names it at every place.
        list: Vec<usize>,
        _data: Vec<u8>,
    }

    impl Running {
        /// `None` without the title.
        pub fn new() -> Option<Self> {
            let image = read()?;
            let base = reserve(image.len());
            commit(base, image);
            let mut data = vec![0; 0x1_4000];
            data[8] = 1;
            Some(Self { base, list: vec![data.as_ptr() as usize; 256], _data: data })
        }

        /// Calls functions of the title's, with our data for the thread's own.
        ///
        /// # Safety
        /// What is called is as the type says, and `what` does nothing else: the thread's own data is out of reach.
        pub unsafe fn run<T>(&self, what: impl FnOnce() -> T) -> T {
            let own: usize;
            // SAFETY: this thread's pointer to the list of its data, which is put back.
            unsafe {
                std::arch::asm!("mov {}, gs:[0x58]", out(reg) own, options(nostack));
                std::arch::asm!("mov gs:[0x58], {}", in(reg) self.list.as_ptr(), options(nostack));
                let done = what();
                std::arch::asm!("mov gs:[0x58], {}", in(reg) own, options(nostack));
                done
            }
        }
    }

    /// Puts `code` at `at`, in space from [`reserve`]; it can be written and run.
    pub fn commit(at: usize, code: &[u8]) {
        // SAFETY: pages of a reservation of ours, large enough for `code`.
        unsafe {
            assert_ne!(VirtualAlloc(at, code.len(), 0x1000, 0x40), 0);
            std::ptr::copy_nonoverlapping(code.as_ptr(), at as *mut u8, code.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the host takes: keys and texts within its limits, no key twice.
    #[test]
    fn the_settings_fit_the_host() {
        let all: Vec<[&str; 3]> =
            FIXES.iter().map(|fix| [fix.key, fix.label, fix.description]).chain(distance::TEXTS).chain([speed::TEXT]).collect();
        for (n, [key, label, description]) in all.iter().enumerate() {
            assert!((1..=128).contains(&key.len()) && label.len() <= 256 && description.len() <= 1024);
            assert!(all[..n].iter().all(|other| other[0] != *key));
            assert!(!description.contains("  "), "{description}");
        }
    }

    /// No two fixes write the same bytes.
    #[test]
    fn the_places_do_not_meet() {
        let mut places = [
            (aim::SCALE_AT, 5),
            (aim::MARGIN_AT, aim::MARGIN.len()),
            (shadows::WAY_AT, shadows::WAY.len()),
            (trees::LOAD_AT, trees::LOAD.len()),
            (textures::FLAG_AT, textures::FLAG.len()),
            (textures::BIAS_AT, 5),
            (distance::TABLE_AT, 5),
            (distance::PEOPLE_AT, 5),
            (distance::ENDS[0].0, 8),
            (distance::ENDS[1].0, 8),
            (distance::ENDS[2].0, 8),
            (speed::FAST_AT, 5),
        ];
        places.sort_unstable();
        assert!(places.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0));
    }
}
