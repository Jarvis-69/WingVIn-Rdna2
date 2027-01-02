//! Things keep their finer models farther out, and buildings their real selves.
//!
//! A thing of the title's has up to four models, each with the distance where the next and coarser one takes its place.
//! Whoever chooses one (`title+0xB0760`) multiplies those distances by one factor of a table, which stands for nothing
//! else: how far out a thing is drawn at all goes by others. The height of the picture is nowhere in it, so 1440 lines
//! get the same models at the same distance as 1080, each a third larger in pixels. Nothing is drawn farther out than
//! before, so a finer model costs its triangles only.
//!
//! Three places are changed, all or none:
//! - the call that writes the table as a world starts ([`TABLE_AT`]) is followed by one of ours, which puts the player's
//!   factors there: [`MODELS`], and [`BUILDINGS`] for how far out a building is real before a plain one stands in for it.
//!   The title reads both once a frame, so a change in the menu is seen at once;
//! - groups of things ask for the distances themselves, through the title's tables of functions ([`ENDS`]), and get them
//!   without the factor for models. By those distances the card draws each thing of a group with one of the models chosen
//!   for it, and its shadow: where the two differ there is none. Ours are called in between and put the factor in;
//! - people have four distances of their own. They get the factor for models as the title loads them ([`PEOPLE_AT`]).
//!
//! From LarpSandwich Native by MochaMishu (`model_detail.rs`, `people.rs`, `trees.rs`, c7ed371), by way of
//! recompdev/tequila (de20e6829); both GPL-3.0-or-later.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use pengvin_mod::config::ConfigId;
use pengvin_mod::hooks::Regs;
use pengvin_mod::{Host, LogLevel};

/// `call` [`TABLE`], the only one. Right behind it the title copies the table to the two that are read.
pub const TABLE_AT: usize = 0x1DF_508E;
/// Writes the table.
pub const TABLE: usize = 0x5EF_EEE0;
/// Of the table: which model a thing gets, and how far out the real one of a near and a far building goes. Both are 1.
const MODELS: usize = 0xA15_E0A8;
const BUILDINGS: usize = 0xA15_E0AC;
/// What the title has made of it for this frame: how far out everything is drawn, and which model a thing gets.
const FRAME_ALL: usize = 0xA15_E100;
const FRAME_MODELS: usize = 0xA15_E128;

/// Where the title's tables name the function that says at which distances a thing's models end, and that function.
pub const ENDS: [(usize, usize); 3] =
    [(0x646_D1E8, 0x557_9CE0), (0x646_D858, 0x557_9CE0), (0x646_DEB8, 0x4ED_F2B0)];

/// `call` [`PEOPLE`], the only one.
pub const PEOPLE_AT: usize = 0x2BC_2DE4;
/// Makes the four factors for people out of the distances a mode of the title's has.
pub const PEOPLE: usize = 0x5EC_3FF0;
/// People's four distances and their factors.
const PEOPLE_ENDS: usize = 0x925_1B94;
const PEOPLE_FACTORS: usize = 0x925_1C34;

/// The height the title's distances are taken to be made for. (It names none itself.)
const LINES: f32 = 1080.0;

/// What the menu offers, and the factor; `None`: by the height of the picture.
const MODEL_CHOICES: [(&str, Option<f32>); 4] =
    [("As in the game", Some(1.0)), ("For your screen", None), ("1.5x", Some(1.5)), ("2x", Some(2.0))];
const BUILDING_CHOICES: [(&str, Option<f32>); 4] =
    [("As in the game", Some(1.0)), ("1.5x", Some(1.5)), ("2x", Some(2.0)), ("3x", Some(3.0))];

/// The key, the label and the description of each.
pub const TEXTS: [[&str; 3]; 2] = [
    [
        "models",
        "Finer models reach",
        "How far out things and people keep their finer models. The game takes no account of the picture's height. \
         For your screen: a third farther on 1440 lines, twice as far on 2160. Nothing is drawn farther out than before, \
         so it costs little.",
    ],
    [
        "buildings",
        "Real buildings reach",
        "How far out buildings have their real models and textures before plain ones stand in for them. \
         Takes more card memory.",
    ],
];

/// Where the title is.
static BASE: AtomicUsize = AtomicUsize::new(0);
/// Whether all places are taken: until then the title's table stays as it is, and so does everything else here.
static ALL: AtomicU64 = AtomicU64::new(0);

/// What is asked for, and what the title had.
struct State {
    host: Option<Host>,
    models: Option<f32>,
    buildings: Option<f32>,
    /// What stands in the table by now, once the title has written it.
    table: Option<[f32; 2]>,
    /// The title's own factors for people, once it has made them.
    people: Option<[f32; 4]>,
}

static STATE: Mutex<State> =
    Mutex::new(State { host: None, models: Some(1.0), buildings: Some(1.0), table: None, people: None });

/// A number of the title's.
///
/// # Safety
/// `at` is a number of the title's, aligned; it reads and writes each whole.
unsafe fn cell<'a>(at: usize) -> &'a AtomicU32 {
    // SAFETY: by the caller; the image stays for the process.
    unsafe { AtomicU32::from_ptr(at as *mut u32) }
}

fn number(cell: &AtomicU32) -> f32 {
    f32::from_bits(cell.load(Ordering::Relaxed))
}

/// The factor for a picture of so many lines.
fn by_height(lines: u32) -> f32 {
    (lines as f32 / LINES).clamp(1.0, 2.0)
}

/// People's factors for models `times` as far out, unless a distance would be none or come before the one in front of it.
fn farther_people(ends: [f32; 4], factors: [f32; 4], times: f32) -> Option<[f32; 4]> {
    let new = factors.map(|factor| factor * times);
    let mut before = 0.0;
    for end in ends.into_iter().zip(new).map(|(end, factor)| end * factor) {
        if !end.is_finite() || end <= 0.0 || end < before {
            return None;
        }
        before = end;
    }
    Some(new)
}

/// The part of the factor for models that the distances of a group do not have. (While the view is zoomed in, or something
/// else has the camera, the title leaves out what the table says: then there is none.)
fn missing(all: f32, models: f32) -> f32 {
    let times = models / all;
    if (0.25..=4.0).contains(&times) { times } else { 1.0 }
}

/// Puts the ends of the models before the `last` one `times` as far out. The last one stays: behind it there is nothing, and
/// none of the others goes past it. Ends that were the same stay the same: between them a model is left out.
fn farther(ends: &mut [f32; 4], last: usize, times: f32) {
    if times == 1.0 || !(1..=3).contains(&last) {
        return;
    }
    let were = *ends;
    if were[0] <= 0.0 || !were[last].is_finite() || !were[..=last].windows(2).all(|two| two[0] <= two[1]) {
        return;
    }
    for i in (0..last).rev() {
        let limit = ends[i + 1];
        let end = were[i] * times;
        ends[i] = if were[i] == were[i + 1] {
            limit
        } else if end < limit {
            end
        } else {
            limit.next_down()
        };
    }
}

impl State {
    fn factors(&self) -> [f32; 2] {
        let lines = || self.host.map_or(0, |host| host.memory_ext().output_size().1);
        [self.models.unwrap_or_else(|| by_height(lines())), self.buildings.unwrap_or(1.0)]
    }

    /// Puts what is asked for where the title reads it, as far as that is there.
    fn put(&mut self, base: usize) {
        let factors = self.factors();
        if let Some(table) = &mut self.table {
            for ((at, now), factor) in [MODELS, BUILDINGS].into_iter().zip(table).zip(factors) {
                // SAFETY: two numbers of the title's table. One that is no longer what was put there is somebody else's.
                let cell = unsafe { cell(base + at) };
                let (was, new) = (now.to_bits(), factor.to_bits());
                if cell.compare_exchange(was, new, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                    *now = factor;
                }
            }
        }
        if let Some(own) = self.people {
            // SAFETY: the four distances and the four factors, which the title has made.
            let four = |at: usize| [0, 4, 8, 12].map(|i| unsafe { cell(base + at + i) });
            if let Some(new) = farther_people(four(PEOPLE_ENDS).map(number), own, factors[0]) {
                four(PEOPLE_FACTORS).into_iter().zip(new).for_each(|(cell, to)| cell.store(to.to_bits(), Ordering::Relaxed));
            }
        }
    }

    fn say(&self, what: &str) {
        if let Some(host) = self.host {
            let [models, buildings] = self.factors();
            host.log(
                LogLevel::Info,
                &format!("distance: {what}: finer models {models:.2} times as far out, real buildings {buildings:.2}"),
            );
        }
    }
}

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The title has written its table: each of ours is 1 in it.
unsafe extern "C" fn table_written(_: usize, _: *mut Regs) {
    let base = BASE.load(Ordering::Relaxed);
    let mut state = state();
    state.table = Some([1.0; 2]);
    state.put(base);
    state.say("a world starts");
}

/// The title has made its factors for people.
unsafe extern "C" fn people_loaded(_: usize, _: *mut Regs) {
    let base = BASE.load(Ordering::Relaxed);
    let mut state = state();
    // SAFETY: the four numbers the title's function has just written.
    state.people = Some([0, 4, 8, 12].map(|i| number(unsafe { cell(base + PEOPLE_FACTORS + i) })));
    state.put(base);
}

type Ends = unsafe extern "win64" fn(*const c_void, *mut [f32; 4], *mut [f32; 4]) -> u32;

/// In place of one of the title's functions that say at which distances the models of a thing end: gives back the last
/// model, and writes its four ends and how wide the way to the next model is before each.
unsafe extern "win64" fn ends<const N: usize>(thing: *const c_void, ends: *mut [f32; 4], widths: *mut [f32; 4]) -> u32 {
    let base = BASE.load(Ordering::Relaxed);
    // SAFETY: the title's function of the same kind, whose place this took, with its own arguments: it has written the four
    // ends, aligned, when it comes back. The two others are numbers of the title's.
    unsafe {
        let title = std::mem::transmute::<usize, Ends>(base + ENDS[N].1);
        let last = title(thing, ends, widths);
        let times = missing(number(cell(base + FRAME_ALL)), number(cell(base + FRAME_MODELS)));
        farther(&mut *ends, last as usize, times);
        last
    }
}

fn pick(choices: &[(&str, Option<f32>)], index: u32) -> Option<f32> {
    choices.get(index as usize).map_or(Some(1.0), |choice| choice.1)
}

unsafe extern "C" fn models_chosen(_: usize, _: ConfigId, index: u32) {
    ask(Some(pick(&MODEL_CHOICES, index)), None);
}

unsafe extern "C" fn buildings_chosen(_: usize, _: ConfigId, index: u32) {
    ask(None, Some(pick(&BUILDING_CHOICES, index)));
}

/// Has other factors from now on.
pub fn ask(models: Option<Option<f32>>, buildings: Option<Option<f32>>) {
    let mut state = state();
    state.models = models.unwrap_or(state.models);
    state.buildings = buildings.unwrap_or(state.buildings);
    if ALL.load(Ordering::Acquire) != 0 {
        state.put(BASE.load(Ordering::Relaxed));
        state.say("changed");
    }
}

/// Puts the two settings in the menu. They count at once.
pub fn settings(host: &Host) {
    let settings = host.config();
    let labels = |choices: &[(&'static str, Option<f32>); 4]| choices.map(|choice| choice.0);
    let [[key, label, about], [key2, label2, about2]] = TEXTS;
    let models = settings.register_choice(key, label, about, &labels(&MODEL_CHOICES), 1, Some(models_chosen), 0);
    let buildings = settings.register_choice(key2, label2, about2, &labels(&BUILDING_CHOICES), 0, Some(buildings_chosen), 0);
    let mut state = state();
    state.host = Some(*host);
    state.models = pick(&MODEL_CHOICES, models.map_or(0, |id| settings.get_choice(id)));
    state.buildings = pick(&BUILDING_CHOICES, buildings.map_or(0, |id| settings.get_choice(id)));
}

/// Has all places taken when the title starts, or none of them count.
pub fn place(host: &Host) -> Result<(), String> {
    let base = host.title_base();
    BASE.store(base, Ordering::Relaxed);
    let hooks = host.hooks();
    for (n, ours) in [ends::<0> as Ends, ends::<1>, ends::<2>].into_iter().enumerate() {
        let (at, title) = ENDS[n];
        // SAFETY: one whole pointer to a function in a table of the title's (the host compares it), made one to a function
        // that takes and gives back the same and stays for the process. With a factor of 1 it changes nothing.
        if !unsafe { hooks.stage_patch(base + at, &(base + title).to_le_bytes(), &(ours as usize).to_le_bytes()) } {
            return Err(format!("title+{at:#x} does not name the function this is for"));
        }
    }
    let calls: [(usize, usize, pengvin_mod::hooks::HookCallback); 2] =
        [(TABLE_AT, TABLE, table_written), (PEOPLE_AT, PEOPLE, people_loaded)];
    for (at, title, ours) in calls {
        // SAFETY: a direct call (the host compares it); the callback and the gate are this library's, which stays for the
        // process. Nothing of the call is changed.
        if !unsafe { hooks.stage_call(base + at, base + title, None, Some(ours), 0, Some(&ALL), false) } {
            return Err(format!("title+{at:#x} is not the call this is for"));
        }
    }
    ALL.store(1, Ordering::Release);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_copy::{self, Running};
    use iced_x86::{Decoder, DecoderOptions, Mnemonic};

    #[test]
    fn a_picture_of_more_lines_has_its_models_farther_out() {
        assert_eq!([0, 720, 1080, 1440, 1620, 2160, 4320].map(by_height), [1.0, 1.0, 1.0, 1440.0 / 1080.0, 1.5, 2.0, 2.0]);
        assert_eq!([0, 2, 3, 9].map(|i| pick(&MODEL_CHOICES, i)), [1.0, 1.5, 2.0, 1.0].map(Some));
        assert_eq!(pick(&MODEL_CHOICES, 1), None);
        assert_eq!([0, 1, 2, 3, 4].map(|i| pick(&BUILDING_CHOICES, i)), [1.0, 1.5, 2.0, 3.0, 1.0].map(Some));
    }

    #[test]
    fn a_group_gets_what_this_frame_has_of_the_factor() {
        assert_eq!([(1.0, 1.0), (1.5, 1.5), (1.0, 2.0), (1.5, 3.0)].map(|(all, models)| missing(all, models)), [1.0, 1.0, 2.0, 2.0]);
        assert_eq!(missing(1.5, 1.0), 1.0 / 1.5);
        let none = [(0.0, 1.0), (1.0, 0.0), (1.0, 5.0), (f32::NAN, 1.0), (1.0, f32::INFINITY), (0.0, 0.0)];
        assert!(none.into_iter().all(|(all, models)| missing(all, models) == 1.0));
    }

    #[test]
    fn the_ends_go_out_and_stay_in_order() {
        let out = |mut ends: [f32; 4], last, times| {
            farther(&mut ends, last, times);
            ends
        };
        let four = [18.0, 30.0, 45.0, 9998.0];
        assert_eq!(out(four, 3, 1.5), [27.0, 45.0, 67.5, 9998.0]);
        assert_eq!(out(four, 3, 1.0), four);
        assert_eq!(out([10.0, 50.0, 0.0, 0.0], 1, 1.5), [15.0, 50.0, 0.0, 0.0]);
        // None goes past the last.
        let near = out([18.0, 30.0, 45.0, 55.0], 3, 2.0);
        assert_eq!((near[0], near[3]), (36.0, 55.0));
        assert!(near.windows(2).all(|two| two[0] < two[1]), "{near:?}");
        // WingVIn leaves out a tree's models in between by ends that are the same (`tree_lod/transitions.rs`).
        assert_eq!(out([24.0, 24.0, 24.0, 9998.0], 3, 2.0), [48.0, 48.0, 48.0, 9998.0]);
        assert_eq!(out([24.0, 55.0, 55.0, 55.0], 3, 3.0), [55.0f32.next_down(), 55.0, 55.0, 55.0]);
        // What is no row of ends stays.
        for (last, second) in [(0, 30.0), (4, 30.0), (9, 30.0), (3, 0.0), (3, 60.0), (3, f32::NAN)] {
            let row = [18.0, second, 45.0, 9998.0];
            assert_eq!(out(row, last, 2.0).map(f32::to_bits), row.map(f32::to_bits));
        }
        assert_eq!(out([18.0, 30.0, 45.0, f32::INFINITY], 3, 2.0), [18.0, 30.0, 45.0, f32::INFINITY]);
    }

    #[test]
    fn peoples_factors_go_up_together_or_not_at_all() {
        const METRES: [f32; 4] = [5.0, 20.0, 60.0, 70.0];
        assert_eq!(farther_people(METRES, [1.0; 4], 1.5), Some([1.5; 4]));
        assert_eq!(farther_people(METRES, [2.0, 0.75, 0.5, 1.0], 2.0), Some([4.0, 1.5, 1.0, 2.0]));
        // A mode may leave out a model by two ends that are the same.
        assert_eq!(farther_people(METRES, [4.0, 1.0, 1.0, 1.0], 1.5), Some([6.0, 1.5, 1.5, 1.5]));
        for bad in [0.0, -1.0, f32::NAN, f32::INFINITY, 0.1] {
            assert_eq!(farther_people(METRES, [1.0, 1.0, 1.0, bad], 1.5), None);
        }
    }

    /// The calls go where this says, the tables name the functions this says, and nobody else calls them.
    #[test]
    fn the_places_are_the_titles() {
        let Some(title) = title_copy::read() else { return };
        for (at, to) in [(TABLE_AT, TABLE), (PEOPLE_AT, PEOPLE)] {
            let call = Decoder::with_ip(64, &title[at..at + 5], at as u64, DecoderOptions::NONE).decode();
            assert_eq!((call.mnemonic(), call.near_branch64()), (Mnemonic::Call, to as u64));
            let whole: Vec<_> = Decoder::with_ip(64, &title[to..to + 0x140], to as u64, DecoderOptions::NONE)
                .iter()
                .take_while(|i| i.mnemonic() != Mnemonic::Ret)
                .collect();
            assert!(whole.iter().all(|i| i.mnemonic() != Mnemonic::Call), "it calls nothing");
        }
        for (at, to) in ENDS {
            assert_eq!(title[at..at + 8], (0x1_4000_0000 + to).to_le_bytes());
        }
    }

    /// The title's own functions, run over its own table: it is 1 before, and with our factor the choice for one thing and
    /// the ends for a group are of one mind at every distance.
    #[test]
    fn the_title_chooses_by_the_factor_and_groups_follow() {
        type One = unsafe extern "win64" fn(*mut u32, *mut i32, *const u8, u32, u32, u32, f32, u32, u8, f32);
        let Some(title) = Running::new() else { return };
        // What the callbacks and `ends` go by.
        BASE.store(title.base, Ordering::Relaxed);
        let get = |at: usize| unsafe { number(cell(title.base + at)) };
        let set = |at: usize, to: f32| unsafe { cell(title.base + at).store(to.to_bits(), Ordering::Relaxed) };

        // As a world starts.
        // SAFETY: a function of the title's that writes its own numbers and calls nothing.
        let writes = unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(u8)>(title.base + TABLE) };
        unsafe { title.run(|| writes(0)) };
        assert_eq!([MODELS, BUILDINGS].map(get), [1.0; 2], "what the title says by itself");
        ask(Some(Some(1.5)), Some(Some(2.0)));
        assert_eq!([MODELS, BUILDINGS].map(get), [1.0; 2], "not before the title has written it");
        unsafe { table_written(0, std::ptr::null_mut()) };
        assert_eq!([MODELS, BUILDINGS].map(get), [1.5, 2.0]);
        // A change in the menu, and a number somebody else has put there.
        ALL.store(1, Ordering::Release);
        ask(Some(Some(2.0)), None);
        assert_eq!([MODELS, BUILDINGS].map(get), [2.0, 2.0]);
        set(BUILDINGS, 1.25);
        ask(Some(Some(1.0)), Some(Some(3.0)));
        assert_eq!([MODELS, BUILDINGS].map(get), [1.0, 1.25]);

        // A thing with four models.
        let mut models = [0usize; 0x20];
        models[10..14].fill(1);
        // SAFETY: four numbers inside the array.
        unsafe { models.as_mut_ptr().cast::<u8>().add(0x70).cast::<[f32; 4]>().write([18.0, 30.0, 45.0, 9998.0]) };
        // SAFETY: the title's function that chooses a model.
        let one = unsafe { std::mem::transmute::<usize, One>(title.base + 0xB_0760) };
        let chosen = |distance: f32| {
            let (mut which, mut fade) = (9u32, -1i32);
            // SAFETY: places for its two answers, and the models above.
            unsafe { title.run(|| one(&mut which, &mut fade, models.as_ptr().cast(), 0, 0, 3, distance, 0, 0, 1.0)) };
            which
        };
        // The functions for groups: a table of functions that names their own scale, and a thing that has it and the models.
        for (n, (ours, scale)) in [(ends::<0> as Ends, 0x4E6_56E0), (ends::<1>, 0x4E6_56E0), (ends::<2>, 0x4ED_F480)].into_iter().enumerate() {
            let mut functions = [0usize; 0x40];
            functions[0x180 / 8] = title.base + scale;
            let mut thing = [0usize; 0x80];
            (thing[0], thing[1]) = (functions.as_ptr() as usize, models.as_ptr() as usize);
            #[repr(align(16))]
            struct Four([f32; 4]);
            let row = |ours: Ends| {
                let (mut out, mut widths) = (Four([0.0; 4]), Four([0.0; 4]));
                // SAFETY: the thing above, and two places for four numbers each.
                let last = unsafe { title.run(|| ours(thing.as_ptr().cast(), &mut out.0, &mut widths.0)) };
                (last, out.0, widths.0)
            };
            // SAFETY: the title's own.
            let titles = unsafe { std::mem::transmute::<usize, Ends>(title.base + ENDS[n].1) };
            for (all, factor) in [(1.0, 1.0), (1.0, 4.0 / 3.0), (1.0, 2.0), (1.25, 1.5), (2.5, 1.0)] {
                // What the title makes for a frame: the view's scale, and that times the table's.
                set(FRAME_ALL, all);
                set(0xA15_E110, 1.0);
                set(FRAME_MODELS, all * factor);
                let (last, out, widths) = row(ours);
                assert_eq!(last, 3);
                assert_eq!((last, widths), { let own = row(titles); (own.0, own.2) }, "the ways between models stay");
                // (The title's choice has no scale of the view but through its factor for models.)
                for step in 1..1000 {
                    let distance = step as f32 * 0.25 + 0.01;
                    let group = out.iter().position(|&end| distance < end).unwrap() as u32;
                    assert_eq!(chosen(distance), group, "{n}: {distance} m, {all} x {factor}: {out:?}");
                }
            }
        }
        // A view for which the title leaves the factor out.
        set(FRAME_ALL, 1.0);
        set(FRAME_MODELS, 1.0);
        assert_eq!([10.0, 20.0, 35.0, 50.0].map(chosen), [0, 1, 2, 3]);

        // People.
        [5.0, 20.0, 40.0, 70.0].into_iter().enumerate().for_each(|(i, end)| set(PEOPLE_ENDS + 4 * i, end));
        let mut mode = [0.0f32; 12];
        mode[4..8].copy_from_slice(&[5.0, 30.0, 60.0, 70.0]);
        // SAFETY: a function of the title's that reads four numbers of a mode and writes the four factors.
        let makes = unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(*const f32)>(title.base + PEOPLE) };
        unsafe { title.run(|| makes(mode.as_ptr())) };
        let factors = || [0, 4, 8, 12].map(|i| get(PEOPLE_FACTORS + i));
        assert_eq!(factors(), [1.0, 1.5, 1.5, 1.0]);
        ask(Some(Some(2.0)), None);
        unsafe { people_loaded(0, std::ptr::null_mut()) };
        assert_eq!(factors(), [2.0, 3.0, 3.0, 2.0]);
        ask(Some(Some(1.5)), None);
        assert_eq!(factors(), [1.5, 2.25, 2.25, 1.5], "from the title's own, not from ours");
        ask(Some(Some(1.0)), None);
        assert_eq!(factors(), [1.0, 1.5, 1.5, 1.0]);
    }
}
