// SPDX-License-Identifier: GPL-2.0-or-later
#[path = "../../game/src/settings_card.rs"]
mod settings_card;

use psx_mc::{Card, CardJob, Error, RamCard, Step};
use psx_pad::{button, ActionBinding, ActionMap};
use psx_settings::Profile;
use settings_card::{plan, Plan, CARD_JOB_FRAMES, SETTINGS_FILE};

const OTHER: &str = "BESLES-00000OTHER";
const DATA: &[u8] = b"unrelated save";

fn profile() -> Profile<9, 0> {
    Profile::new(ActionMap::new([ActionBinding::new(button::CROSS, 0); 9]))
}

fn attempt(
    job: &mut CardJob<CARD_JOB_FRAMES>,
    card: &mut Card<RamCard>,
    formatting: bool,
) -> (psx_mc::Result<Plan>, usize) {
    job.begin();
    let mut result = None;
    let mut writes = 0;
    for tick in 0..2000 {
        match job.step(card.device(), tick).unwrap() {
            Step::NeedsPlan => result = Some(plan(job, &profile(), formatting)),
            Step::Writing => writes += 1,
            _ => {}
        }
        if !job.is_busy() {
            return (result.unwrap(), writes);
        }
    }
    panic!("card job did not finish");
}

#[test]
fn a_formatted_replacement_cancels_the_pending_format_without_any_write() {
    let mut job = CardJob::new();
    let mut card = Card::new(RamCard::new());
    assert_eq!(
        attempt(&mut job, &mut card, false),
        (Err(Error::NotFormatted), 0)
    );

    // Replace the blank image during the question, before the second probe.
    let mut card = Card::new(RamCard::new());
    card.format().unwrap();
    card.write(OTHER, "Other game", DATA).unwrap();
    let before = card.device().image().to_vec();
    let outcome = attempt(&mut job, &mut card, true);
    let changed = before
        .iter()
        .zip(card.device().image())
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!((outcome, changed), ((Ok(Plan::Canceled), 0), 0));
    let mut buf = [0; 32];
    assert_eq!(card.read(OTHER, &mut buf), Ok(DATA.len()));
    assert_eq!(&buf[..DATA.len()], DATA);
    assert_eq!(card.read(SETTINGS_FILE, &mut buf), Err(Error::NotFound));

    // A fresh manual save can use that card without clearing other games.
    assert_eq!(attempt(&mut job, &mut card, false).0, Ok(Plan::Queued));
    assert_eq!(card.read(OTHER, &mut buf), Ok(DATA.len()));
    assert_eq!(&buf[..DATA.len()], DATA);
}

#[test]
fn a_confirmed_blank_card_still_formats_and_reloads() {
    let mut job = CardJob::new();
    let mut card = Card::new(RamCard::new());
    assert_eq!(
        attempt(&mut job, &mut card, false),
        (Err(Error::NotFormatted), 0)
    );
    assert!(card.device().image().iter().all(|&b| b == 0));
    let (result, writes) = attempt(&mut job, &mut card, true);
    assert_eq!(result, Ok(Plan::Queued));
    assert!(writes > psx_mc::FORMAT_FRAMES);
    assert_eq!(
        psx_settings::load::<_, 9, 0>(&mut card, SETTINGS_FILE).unwrap(),
        profile()
    );
}
