//! **The start menu** (cloud plan 2026-11-14, item C2): what a player sees
//! before a round. Its pages: the main page (sandbox, campaign, options,
//! keys, quit), the campaign's mission list, an options page for the
//! window's switches in tabs with the focused one's note and default
//! beside them, and the key card (its last tab; also F1 or ? from any
//! page), the run shop / gun range armory (`shop`), and what the build
//! holds (`BuildPage`: what is new, with the lines new to this PC marked,
//! and the things to try with their ticks). Every page fits
//! one screen at every UI size and pages a list too long for it rather
//! than scroll (owner, 11-15 17:31Z: "Having to scroll is horrible"):
//! the inner pages (Options, the keys, the campaign) under a one-line
//! header, the main page as menu A and the shop as shop B, the owner's
//! picks of 19:37Z (`Reports/menu-layout-research-2026-11-15/`,
//! `Reports/shop-b-2026-11-15/`).
//!
//! Like the HUD (`ui`), it holds no game rules: the game hands it the
//! missions, the options (name, choices, default) and the key card, draws
//! it on the UI canvas each frame, and gets back a `StartEvent` when the
//! player picks a round. It is drawn as panels down the left of the screen
//! rather than a centred box, so the live dish behind it (the window plays
//! a round under the menu) stays in view: what is on screen is the
//! simulation (owner, 2026-11-09/10).
//!
//! Keyboard: Up/Down pick a row, Enter takes it, Left/Right change an
//! option (on the keys, turn the page), Tab the next Options tab,
//! PageUp/PageDown a paged list's page, Backspace sets an option back to
//! its default, Esc goes back a page, 1-9 start that mission on the
//! campaign page.

use winit::keyboard::KeyCode;

pub use crate::mould::dps::Dps;
use super::canvas::{Align, Canvas, Rect, Rgba, Weight};
use super::controls::Button;
use super::icons::Icon;
use super::ui::theme::*;
use super::ui::{experiment_card, experiment_card_h, experiment_meter, ExpInfo, Experiment, EXP_PER_PAGE, EXP_SHRINK};

mod shop;
mod stars;
pub use shop::COMPARE;
pub use stars::{StarNode, StarView};

/// One switch on the options page: its value is `choices[at]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Opt {
    /// The game's own name for it (the command-line key).
    pub key: String,
    pub label: String,
    pub choices: Vec<String>,
    pub default: usize,
    pub at: usize,
    /// One line on what it does.
    pub note: String,
    /// The Options page's tab it sits on (`in_tab`; the first tab when
    /// empty). Tabs keep each list to a screen (owner, 11-15 17:31Z:
    /// "Having to scroll is horrible").
    pub tab: String,
    /// A declared switch's own words (`experiment`): a tab whose options
    /// all carry them is drawn as the switches' cards, not as rows.
    pub exp: Option<ExpInfo>,
}

impl Opt {
    /// An option whose default is `default`, added to `choices` if missing,
    /// starting at `current` (also added if missing: a command-line value
    /// off the list still shows).
    pub fn new(key: &str, label: &str, choices: &[&str], default: &str, current: &str, note: &str) -> Self {
        let mut c: Vec<String> = choices.iter().map(|s| s.to_string()).collect();
        for v in [default, current] {
            if !c.iter().any(|x| x == v) {
                c.push(v.to_string());
            }
        }
        let find = |v: &str| c.iter().position(|x| x == v).unwrap_or(0);
        let (default, at) = (find(default), find(current));
        Opt { key: key.into(), label: label.into(), choices: c, default, at, note: note.into(), tab: String::new(), exp: None }
    }

    /// The same option as a declared switch, with its owner, date and
    /// reasons (the Experiments tab's cards).
    pub fn experiment(mut self, info: ExpInfo) -> Self {
        self.exp = Some(info);
        self
    }

    /// It as the card draws it (`ui::experiment_card`).
    fn as_experiment(&self) -> Experiment {
        Experiment { key: self.key.clone(), label: self.label.clone(), choices: self.choices.clone(), default: self.default, at: self.at, next: None, info: self.exp.clone().unwrap_or_default() }
    }

    /// The same option on the Options page's tab `tab`.
    pub fn in_tab(mut self, tab: &str) -> Self {
        self.tab = tab.into();
        self
    }

    pub fn value(&self) -> &str {
        &self.choices[self.at]
    }

    pub fn is_default(&self) -> bool {
        self.at == self.default
    }

    fn turn(&mut self, by: isize) {
        let n = self.choices.len() as isize;
        self.at = (self.at as isize + by).rem_euclid(n) as usize;
    }
}

/// A mission on the campaign page.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// What starts it (`mission=STEM`).
    pub stem: String,
    pub name: String,
    /// The goal sentence.
    pub says: String,
    /// A muted line under it (the map and the slime).
    pub detail: String,
    /// Its map drawn small in the note (second polish pass, 11-24: the
    /// note stood two thirds empty); None where the map did not load.
    pub glance: Option<Glance>,
}

/// One line of the game's "what is new" list, as the game hands it over.
#[derive(Clone, Debug, PartialEq)]
pub struct NewsLine {
    /// The day it was written (YYYY-MM-DD) and the lane that wrote it.
    pub date: String,
    pub lane: String,
    /// What the player will see.
    pub sees: String,
    /// How to try it; may be empty.
    pub try_it: String,
    /// No round has been played on this PC on a build that held it.
    pub new: bool,
}

/// One thing to try, with its tick.
#[derive(Clone, Debug, PartialEq)]
pub struct TryLine {
    pub text: String,
    pub tried: bool,
}

/// **What the build says of itself** (the plan of 2026-11-17: "The start
/// menu shows the build number, what is new since the build you last
/// played ... and at most five things worth trying"; the owner that day:
/// features left switched off are a problem because he cannot tell what
/// is on or off or what needs testing). The game fills it from
/// `build::news`; the menu shows the build in the main page's corner, a
/// row that counts the new lines, and a page of two tabs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuildPage {
    /// "build 3127", the page's name, and the whole of it for the corner
    /// ("build 3127 (d08583d, 2026-11-18)").
    pub name: String,
    pub long: String,
    /// The last build a round was played on here ("build 3098,
    /// 2026-11-17"); None on a PC that has not played.
    pub last: Option<String>,
    /// What is new, the lines new to this PC first, each the newest first.
    pub news: Vec<NewsLine>,
    /// At most five, the most important first.
    pub to_try: Vec<TryLine>,
}

impl BuildPage {
    fn fresh(&self) -> usize {
        self.news.iter().filter(|n| n.new).count()
    }

    fn untried(&self) -> usize {
        self.to_try.iter().filter(|t| !t.tried).count()
    }

    /// One sentence on the news: how much is new, and since which build.
    fn since(&self) -> String {
        let n = self.fresh();
        let last = self.last.as_ref().map_or(String::new(), |l| format!(" ({l})"));
        match (n, &self.last) {
            (0, _) => format!("Nothing new since you last played{last}"),
            (_, None) => "All of it is new here: no round has been played on this PC yet".into(),
            (1, _) => format!("1 change since you last played{last}"),
            _ => format!("{n} changes since you last played{last}"),
        }
    }

    /// And one on the things to try.
    fn left(&self) -> String {
        match (self.untried(), self.to_try.len()) {
            (_, 0) => String::new(),
            (0, n) => format!("All {n} things to try are ticked"),
            (k, n) => format!("{k} of {n} things to try are not ticked yet"),
        }
    }
}

/// Where a shop row sits on the page (owner, 2026-11-14 16:55Z: "This
/// whole menu should not just be uniform buttons. There should be one area
/// for unlocking/upgrading that should match the player menu from the
/// screen (buildings and tools should be separate menus that you open up).
/// The second area of the screen is for Guns/bullet cards." The first
/// shop, #280, was one list of uniform rows in columns.)
///
/// Since Shop B (owner's pick, 11-15 19:37Z) every area is a tab of one
/// counter, so Buildings and Tools are tabs like Squad, not folders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShopArea {
    /// A tile on the tab named by the row's `group` (Squad, Buildings,
    /// Tools, Dev mode); with no group, a button on the bottom bar (the gun
    /// range's tools).
    Upgrades,
    /// A gun, a row of the Guns tab's table.
    Guns,
    /// A turret design, a row of the Guns tab's second table, under the
    /// guns (owner, 2026-11-28 05:49Z: turrets "should be in the gun
    /// section"); owned, on the Owned tab, the one in the loadout shown
    /// `on` and heading its table.
    Turrets,
    /// A bullet card: those `on` fill the carried gun's slots, those in
    /// the `BAG` group sit in the bag under them, the rest on the tab named
    /// by their `group` (Cards; the range's Bullets and its shelves).
    Cards,
}

/// The group of the cards owned and out of the gun.
pub const BAG: &str = "In the bag";

/// The shop's tab of every gun, turret design and device owned, each
/// tagged with the loadout it is in (2026-11-27, the loadout page's
/// redesign: they were split over Guns, Buildings and Tools).
pub const OWNED: &str = "Owned";

/// The group of the rows the shop draws on its row of loadouts (show one,
/// its quick-build switch, a new one), not on a tab or the bottom bar.
pub const LOADOUT_ROW: &str = "Loadouts";

/// A loadout as a card on the shop's row of loadouts, over the gun slots
/// (2026-11-27; the owner, 21:43Z: "Does the page for creating gun and
/// turret loadouts need to be improved?"). Until then each was a small
/// "2: Gun turret" button on the bottom bar between Give up and Reroll,
/// what used it said only in its hover text, and Quick build showed only
/// for the loadout open.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadoutCard {
    /// Its number, from 1.
    pub n: usize,
    /// What it holds: "Carbine", "Gun turret", "Mine layer", "Plain rifle".
    pub holds: String,
    /// What kind of thing that is, as the gun slots' label: "Gun",
    /// "Turret", "Device", "Empty".
    pub kind: String,
    pub icon: Icon,
    /// Who uses it, shortest first: "Squads", "Squad 2", "Devices";
    /// empty for a turret's (its quick-build switch says it) or a spare.
    pub roles: Vec<String>,
    /// Its cards.
    pub cards: usize,
    /// The one the gun slots show.
    pub shown: bool,
    /// The shop row that shows it (`Hit::Do`).
    pub row: usize,
    /// A turret loadout's quick-build switch: its shop row, and the Build
    /// page button it is (from 1) while on.
    pub quick: Option<(usize, Option<u8>)>,
}

/// A gun's number as a shop bar: its label, 0 to 1, its value.
pub type Stat = (String, f32, String);

/// A row of the run's shop page (the game fills it: `mould::run::Run::shop`).
#[derive(Clone, Debug, PartialEq)]
pub struct ShopRow {
    /// The tab it sits on (a card's shelf, `BAG`, "Guns", an upgrade's
    /// group; an empty group is a tool on the shop's bottom bar).
    pub group: String,
    pub area: ShopArea,
    pub icon: Icon,
    /// The icon's colour (a card's kind, a lucky gun's gold).
    pub tint: Rgba,
    pub name: String,
    pub about: String,
    /// Its price, or empty.
    pub price: String,
    /// "2/4", "owned", "in the gun"...
    pub state: String,
    /// A pick does something now (bright), or not (dim).
    pub ready: bool,
    /// The carried gun, a card in it.
    pub on: bool,
    /// Levels owned of most, as pips (0 of 0: none drawn).
    pub level: (u8, u8),
    /// A gun's numbers as bars: label, 0-1, the value.
    pub bars: Vec<(String, f32, String)>,
    /// A card's budget cost, as pips.
    pub cost: u32,
    /// A rolled bullet's set (slug, needle, buckshot), as a glyph in the
    /// card's corner, as the HUD's loadout strip badges it.
    pub badge: Option<Icon>,
    /// Its place in a grid of bullets, row and column, each as an order
    /// and a name (the gun range's shelf: shape by payload, so its tiles
    /// need no names). A tab lays out as the grid only when each of its
    /// cards has its own cell.
    pub cell: Option<((u8, String), (u8, String))>,
    /// The gun's estimated damage a second once this is picked (a card
    /// bought or put in, taken out; a gun carried), against `Shop::dps`
    /// (`mould::dps`; the owner, 2026-11-22); None where it changes no gun.
    /// Two numbers from 12-01, standing and walking in (`dps::Dps`).
    pub dps: Option<Dps>,
    /// The gun has no room for it now (slots or budget), so it would go to
    /// the bag: `dps` is the gun's with it in all the same.
    pub no_room: bool,
    /// The gun's stats once this is picked, as bars on `Shop::stats`'s
    /// scale (damage a shot, fire rate, range, speed, aim; the owner,
    /// 2026-11-22 08:53Z); empty where it changes no gun.
    pub stats: Vec<(String, f32, String)>,
    /// A card on the shelf tried on (`Shop::was`): its copy in the gun or
    /// the bag, marked on its tile, which can be moved as if owned.
    pub trying: bool,
    /// The mark an offer that beats the planet ahead's slime carries (the
    /// planet's Beat it line, `menu::counters`): "vs the Sprawler", amber
    /// on its tile (the store review, 12-16, mock-up 2). It
    /// informs without ranking: it says what the offer is good against
    /// here, not that it is better.
    pub counter: Option<String>,
    /// An upgrade's part of its tab (the store review's mock-up 5, 12-16):
    /// "Fight", "Survive" or "Earn"; the tab lays them out in a column
    /// each, headed, where they fit (`menu::item_part`). Empty: none.
    pub part: String,
    /// What a card is for, as a tag under its name (Scott's pick B on the
    /// store review's card, 12-16 21:42Z: the shelf's DPS change in plain
    /// grey, with a tag for the card's role): "Damage", "Fire",
    /// "Control" or "Combo"; a rolled bullet its payload's
    /// (`draw::card_role`). Empty: none.
    pub role: String,
}

impl ShopRow {
    /// A row with the plain look; the game sets the rest.
    pub fn new(group: &str, area: ShopArea, icon: Icon, name: &str) -> Self {
        ShopRow { group: group.into(), area, icon, tint: TEXT, name: name.into(), about: String::new(), price: String::new(), state: String::new(), ready: false, on: false, level: (0, 0), bars: Vec::new(), cost: 0, badge: None, cell: None, dps: None, no_room: false, stats: Vec::new(), trying: false, counter: None, part: String::new(), role: String::new() }
    }
}

/// The run's shop, between two levels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shop {
    /// "Planet 3 next: the Swarmer on the Rim".
    pub heading: String,
    /// Lines under it (the run so far, what the gun holds).
    pub lines: Vec<String>,
    /// The points to spend, as shown.
    pub purse: String,
    pub rows: Vec<ShopRow>,
    /// The carried gun's slots and its budget (used, all).
    pub slots: u32,
    pub budget: (u32, u32),
    /// The gun range's armory, not a run's shop: its buttons go back to
    /// the range or leave it, and Esc goes back to the range.
    pub range: bool,
    /// The armory of a gun range opened from a run's shop (`Run::from_shop`):
    /// its way out goes back to that shop.
    pub from_shop: bool,
    /// A run's shop that can open the gun range on its offers
    /// (`StartEvent::ShopRange`): a button on its bottom bar.
    pub to_range: bool,
    /// The gun slots show the turrets' deck (`run::Pick::EditTurrets`):
    /// the bench is named for them, not the carried gun.
    pub turrets: bool,
    /// The estimated damage a second of the gun the slots show, one
    /// soldier (`mould::dps`; the owner, 2026-11-22), standing and walking
    /// in as fitted to the game (12-01).
    pub dps: Option<Dps>,
    /// The run's first turret (the Sentry it starts with) and its near /
    /// far DPS with its loadout's cards: what a turret for sale is weighed
    /// against (12-12; until then the pane weighed a turret against the
    /// squad's gun, so every turret read worse than "the starter").
    pub turret_base: Option<(String, Dps)>,
    /// The gun the slots show, as `ShopRow::stats` (its tick on a row's
    /// bars).
    pub stats: Vec<(String, f32, String)>,
    /// The bench's name: the loadout shown and its gun (2026-11-19); empty
    /// names it by the carried gun, as before.
    pub bench: String,
    /// The loadout panel opened on a planet (H): its one button goes back
    /// to the planet, as Esc does, and nothing is for sale.
    pub field: bool,
    /// The planet ahead as a small map for the pane (`Glance`); None in
    /// the armory.
    pub glance: Option<Glance>,
    /// The pane's label over its lines when nothing is picked; None says
    /// "THE PLANET AHEAD" (the endless mode's: the next wave, 12-01).
    pub pane: Option<String>,
    /// The planet ahead's slime and its one line (`run::does_to_you`),
    /// in the pane above the briefing (the planet's introduction, 11-24).
    pub slime: Option<(String, String)>,
    /// What beats that slime (`menu::beat_it`), a line at the foot of its
    /// block in the accent after "Beat it:".
    pub beat: Option<String>,
    /// The planet ahead's slime and what beats it in one line, pinned at
    /// the top of the pane while an offer is picked (the store review,
    /// 12-16: the briefing went away once you picked a card, so the
    /// advice was gone just when you weighed a buy). None: no counter
    /// known (the Grudge), the range, and the loadout panel on a planet.
    pub pin: Option<(String, String)>,
    /// The endless mode's pick of three between waves (`run::Sale::Pick`):
    /// one card is taken, free, and the others go, so the pane offers no
    /// "Take all" and its how-to says so (the store review, 12-16).
    pub pick_one: bool,
    /// The planet ahead's twist, if it rolled one (`run::PlanetTwist`):
    /// its name and line, a block under the slime's in ice blue.
    pub twist: Option<(String, String)>,
    /// The run so far, as the top bar's strip (Look D, 11-24); None in the
    /// armory.
    pub run: Option<RunView>,
    /// Each card in the gun's slots, in order: the shot it joins
    /// (`mould::rounds::shots`), for the fused shots (the owner's pick,
    /// 2026-11-24 15:51Z). Empty: the slots are drawn one by one.
    pub shots: Vec<ShotTag>,
    /// The shot of the gun's own plain bullet that leftover cards go on,
    /// drawn as a ghost card after them; None when there is none.
    pub plain_shot: Option<u8>,
    /// The run's loadouts, as the row of cards over the gun slots; empty
    /// in the gun range, which has one gun.
    pub loadouts: Vec<LoadoutCard>,
    /// The "New loadout" row, the last card of that row, while there is
    /// room for one more.
    pub new_loadout: Option<usize>,
    /// While a card on the shelf is tried on (the owner, 2026-11-28
    /// 08:37Z: a picked card shows up in the gun, or the bag, and can be
    /// moved as if owned), the slots show the gun with it and `dps` and
    /// `stats` are that gun's; this is the gun as it is really, which the
    /// shelf's chips and the pane measure against.
    pub was: Option<(Option<Dps>, Vec<Stat>)>,
    /// The hidden test fight of the gun the slots show (the owner's pick,
    /// 2026-12-01 22:15Z, "Fitted formula plus a test fight"; the window's
    /// `testfight.rs`): short rounds in the gun range's box against the
    /// planet ahead's slime, filled in as they finish. None outside a
    /// run's shop.
    pub test: Option<TestFight>,
    /// The same for the gun as it is really, while a card is tried on.
    pub test_was: Option<TestFight>,
    /// The cards on trial (12-05: several at once), for the pane's Buy
    /// all; None when none is.
    pub trial: Option<TrialBuy>,
}

/// The cards tried on in the shop, summed for the pane's Buy all.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrialBuy {
    /// How many are on trial.
    pub count: usize,
    /// Their prices together, as shown; empty where they are free.
    pub price: String,
    /// The points reach it.
    pub ready: bool,
}

/// A gun's hidden test fight (`Shop::test`): a row a box.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestFight {
    pub rows: Vec<TestRow>,
    /// Tries finished, of all.
    pub done: u32,
    pub of: u32,
    /// The box could not be built (no GPU); nothing to show.
    pub failed: bool,
    /// Game seconds a try, and the soldiers on the line.
    pub secs: f32,
    pub squad: u32,
}

/// One box of a test fight: how far its tries got (all killed and how
/// fast, or how many killed), its shots held of all, and the squad's
/// health lost, a mean in soldiers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestRow {
    /// "Standing" (a lump of slime 20 cells out) or "Charged" (it pours
    /// at the squad).
    pub name: String,
    pub tries: u32,
    pub kills: (u64, u64),
    /// Kills a second, low and high over the tries: a try that kills the
    /// whole box counts its time to do it. Not shown (the box runs out of
    /// slime, so strong guns read alike); it colours a tried-on card.
    pub rate: (f32, f32),
    /// Tries that killed the whole box, and their times, fastest and
    /// slowest, seconds.
    pub cleared: u32,
    pub clear: (f32, f32),
    pub held: u32,
    pub fired: u32,
    pub hurt: f32,
}

impl Shop {
    /// The gun the shelf's cards are measured against: as it really is,
    /// not with a card being tried on.
    pub fn base(&self) -> (Option<Dps>, &[(String, f32, String)]) {
        match &self.was {
            Some((d, st)) => (*d, st.as_slice()),
            None => (self.dps, self.stats.as_slice()),
        }
    }
}

/// Which shot a card in the gun's slots joins (`mould::rounds::Shot`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotTag {
    /// Shot `n` of the gun's turn, from 0.
    Fired(u8),
    /// A card that rides on every bullet.
    Every,
    /// A card with nothing to act on: it does nothing.
    Idle,
}

/// One planet of a run as the run's strip draws it (Look D, 11-24): its
/// name and its slime, which the strip names on hover (Direction 11-24:
/// so planets past the eighth read as new pairings if the run grows).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RunStop {
    /// "Dreskor".
    pub name: String,
    /// "The Drifter".
    pub slime: String,
    /// Stars won on it; None until it is freed.
    pub stars: Option<u8>,
    /// The planet next or being played, or where the run ended.
    pub here: bool,
    /// The run was lost here.
    pub lost: bool,
}
/// The landing card over the shop (`StartMenu::landing`): the shop
/// dimmed, and in its middle the planet ahead as the planet's own landing
/// card will name it.
fn landing_card(c: &mut Canvas, kicker: &str, title: &str, line: &str, s: f32) {
    let (sw, sh) = (c.screen.0 as f32, c.screen.1 as f32);
    c.rrect(Rect::new(0.0, 0.0, sw, sh), 0.0, [4, 6, 8, 190]);
    let w = (520.0 * s).min(sw - 32.0 * s);
    let tw = w - 48.0 * s;
    let h = if line.is_empty() { 104.0 * s } else { 132.0 * s };
    let r = Rect::new((sw - w) / 2.0, (sh - h) / 2.0, w, h);
    c.shadow(r, 14.0 * s, 24.0 * s, 6.0 * s, SHADOW);
    c.panel(r, 14.0 * s, PANEL_TOP, PANEL_BOTTOM, 1.0, EDGE);
    c.rrect(Rect::new(r.x + 24.0 * s, r.y, w - 48.0 * s, 3.0 * s), 1.5 * s, WARN);
    let cx = r.x + w / 2.0;
    c.text_fit(Weight::Medium, 13.5 * s, (cx, r.y + 34.0 * s), Align::Centre, kicker, tw, MUTED);
    c.text_fit(Weight::SemiBold, 26.0 * s, (cx, r.y + 70.0 * s), Align::Centre, title, tw, WARN);
    if !line.is_empty() {
        c.text_fit(Weight::Medium, 15.5 * s, (cx, r.y + 104.0 * s), Align::Centre, line, tw, TEXT);
    }
}


/// A shade of `n` steps laid side by side: step `k` is what layers 0 to
/// `k` (each `alpha(k / n)`, all of one colour) stacked over it come to,
/// `1 - (1 - a0)(1 - a1)...`, so the picture is the stacked shade's with
/// one shape over each pixel in place of up to `n`.
fn shade_steps(n: usize, alpha: impl Fn(f32) -> u8) -> Vec<u8> {
    let mut clear = 1.0f32;
    (0..n)
        .map(|k| {
            clear *= 1.0 - alpha(k as f32 / n as f32) as f32 / 255.0;
            (255.0 * (1.0 - clear)).round() as u8
        })
        .collect()
}

/// A run as the menu and the shop show it (Look D, 11-24): its planets,
/// its points, and its play time where the run keeps one.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RunView {
    pub stops: Vec<RunStop>,
    /// The planet next or being played, from 1.
    pub depth: u32,
    pub points: u32,
    /// Seconds played (Milestone 2's test 2: his run at two hours or
    /// more), paused time out.
    pub played: Option<f32>,
    /// The run is over; won when the last planet was freed.
    pub over: bool,
    pub won: bool,
    /// Saved mid-planet: Back to the run lands in it again.
    pub mid: bool,
}

impl RunView {
    pub fn freed(&self) -> usize {
        self.stops.iter().filter(|p| p.stars.is_some()).count()
    }

    pub fn stars(&self) -> u32 {
        self.stops.iter().filter_map(|p| p.stars).map(u32::from).sum()
    }

    /// "1:12:30", "42:05".
    pub fn clock(secs: f32) -> String {
        let t = secs.max(0.0) as u32;
        let (h, m, s) = (t / 3600, t / 60 % 60, t % 60);
        if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
    }

    /// One line: "Planet 4 of 8 next: 3 freed, 7 stars, 565 points, played 1:12:30".
    pub fn line(&self) -> String {
        let n = self.stops.len();
        let (f, st) = (self.freed(), self.stars());
        let mut l = if self.over && self.won {
            format!("All {n} planets freed, {st} of {} stars", 3 * n)
        } else if self.over {
            // (The summary's title names the planet it ended on.)
            format!("{f} of {n} planets freed, {st} star{}", if st == 1 { "" } else { "s" })
        } else {
            let at = if self.mid { "under way" } else { "next" };
            format!("Planet {} of {n} {at}: {f} freed, {st} star{}, {} points", self.depth, if st == 1 { "" } else { "s" }, self.points)
        };
        if let Some(p) = self.played {
            l += &format!(", played {}", Self::clock(p));
        }
        l
    }
}

/// A run that ended, as the Runs page lists it (Direction 11-24: "the
/// date, planets won, time played, how the run ended (the planet and what
/// killed the squad), and the deck and bodies held"). The game keeps them
/// in `runs.txt` beside the run's save (the window's `runs.rs`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PastRun {
    /// When it ended, "2026-11-24 14:05" (UTC).
    pub date: String,
    pub seed: u64,
    /// "won", "lost" or "given up".
    pub end: String,
    /// The planet it ended on, from 1.
    pub depth: u32,
    /// Real seconds played (`Run::played`).
    pub played: f32,
    /// Each planet of the run: its name, slime and stars (None: not
    /// freed), and the seconds played on it where they are known.
    pub planets: Vec<PastPlanet>,
    /// What ended it, a sentence: "The squad was lost at 6:12: 5 to the
    /// slime's touch, 1 to fire."
    pub why: String,
    /// What the squad held at the end: the guns, the cards, the device
    /// bodies and the relics, each by name.
    pub guns: Vec<String>,
    pub cards: Vec<String>,
    pub bodies: Vec<String>,
    pub relics: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct PastPlanet {
    pub name: String,
    pub slime: String,
    pub stars: Option<u8>,
    pub secs: Option<f32>,
}

impl PastRun {
    /// Planets freed (a dev skip counts, as `Run::line` counts it).
    pub fn freed(&self) -> usize {
        self.planets.iter().filter(|p| p.stars.is_some()).count()
    }

    /// Its planets as the run's strip draws them.
    pub fn stops(&self) -> Vec<RunStop> {
        self.planets
            .iter()
            .enumerate()
            .map(|(k, p)| RunStop { name: p.name.clone(), slime: p.slime.clone(), stars: p.stars, here: k + 1 == self.depth as usize && p.stars.is_none(), lost: self.end == "lost" && k + 1 == self.depth as usize })
            .collect()
    }

    /// The headline: "The home world is free", "Lost on planet 4, Mire",
    /// "Given up on planet 3, Mire".
    pub fn title(&self) -> String {
        let name = self.planets.get((self.depth as usize).saturating_sub(1)).map_or(String::new(), |p| format!(", {}", p.name));
        match self.end.as_str() {
            "won" => "The home world is free".into(),
            "lost" => format!("Lost on planet {}{name}", self.depth),
            _ => format!("Given up on planet {}{name}", self.depth),
        }
    }
}

/// One slime or threat on the Slimes met page (Direction 11-24: "each
/// slime and threat this PC has met: its name, its card line, a small still
/// from the game, how many times it was beaten and how many times it won,
/// and which hint it shows. Grey out the ones not yet met"). The window
/// fills them (`met.rs`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Met {
    pub name: String,
    /// What it is: "The slime of planet 3", "A threat from planet 2".
    pub kind: String,
    /// 0 a slime, 1 a threat, 2 a mini-boss: its section of the page.
    pub group: u8,
    /// Its words in play, and where they show ("On its landing card").
    pub words: String,
    pub said: String,
    /// Its cell in the stills' sheet (`Canvas::still`).
    pub still: Option<u32>,
    /// A picture of the player's own in the live rows, drawn over `still`
    /// (a field note's cut where it was found: place, width, height;
    /// `Canvas::live_cut`).
    pub live: Option<(u32, u32, u32)>,
    pub met: bool,
    /// Planets won with it there, and planets it won.
    pub beaten: u32,
    pub won: u32,
    /// A field note's own lines (`Page::Notes`): the tile's second line in
    /// place of the beaten and won counts, and the pane's last lines.
    pub line: Option<String>,
    pub tail: Vec<String>,
}

/// The fastest win of each planet, from 1, over `runs` (Direction 11-24:
/// "his best time per planet"): a planet won with a star or more whose
/// time is known; a dev skip (no stars) is not a time.
pub fn best_times(runs: &[PastRun], planets: usize) -> Vec<Option<f32>> {
    let mut best = vec![None; planets];
    for r in runs {
        for (k, p) in r.planets.iter().enumerate().take(planets) {
            if let (Some(st), Some(t)) = (p.stars, p.secs) {
                if st > 0 && best[k].is_none_or(|b: f32| t < b) {
                    best[k] = Some(t);
                }
            }
        }
    }
    best
}

/// The run's planets as a row of beads (Look D, 11-24), one a planet, in
/// `r`: freed ones gold with their stars under them, the one ahead ringed
/// in the accent, a lost one red, the rest faint; joined by a line, gold
/// as far as the run has come. Returns the bead under `hover` and what it
/// says ("Planet 3, Drevix: the Trunk. 2 stars").
pub(crate) fn run_strip(c: &mut Canvas, stops: &[RunStop], r: Rect, hover: Option<(f32, f32)>, s: f32) -> Option<(Rect, String)> {
    let n = stops.len();
    if n == 0 {
        return None;
    }
    let step = r.w / n as f32;
    let rad = (step * 0.34).min(11.0 * s).min(r.h * 0.32).max(3.0 * s);
    let stars = step >= 15.0 * s && r.h >= 2.0 * rad + 9.0 * s;
    let cy = if stars { r.y + rad + 1.0 * s } else { r.y + r.h / 2.0 };
    let x = |k: usize| r.x + step * (k as f32 + 0.5);
    let gold: Rgba = [255, 196, 72, 255];
    let reached = stops.iter().rposition(|p| p.stars.is_some() || p.here).unwrap_or(0);
    let lw = (1.5 * s).max(1.0);
    c.rrect(Rect::new(x(0), cy - lw / 2.0, x(n - 1) - x(0), lw), 0.0, [255, 255, 255, 30]);
    if reached > 0 {
        c.rrect(Rect::new(x(0), cy - lw / 2.0, x(reached) - x(0), lw), 0.0, with_alpha(gold, 0.7));
    }
    let mut tip = None;
    for (k, p) in stops.iter().enumerate() {
        let b = Rect::new(x(k) - rad, cy - rad, 2.0 * rad, 2.0 * rad);
        let (fill, ink) = if p.lost {
            (BAD, [20, 12, 12, 255])
        } else if p.stars.is_some() {
            (gold, [40, 26, 6, 255])
        } else {
            ([24, 30, 38, 255], if p.here { TEXT } else { MUTED })
        };
        c.rrect(b, rad, fill);
        if p.here && !p.lost {
            c.outline(b.inset(-2.0 * s), rad + 2.0 * s, 1.5 * s, ACCENT);
        } else if p.stars.is_none() && !p.lost {
            c.outline(b, rad, 1.0, [255, 255, 255, 40]);
        }
        if rad >= 7.0 * s {
            c.text(Weight::SemiBold, (rad * 1.05).min(12.0 * s), (x(k), cy + rad * 0.38), Align::Centre, &(k + 1).to_string(), ink);
        }
        if stars {
            if let Some(won) = p.stars {
                star_dots(c, (x(k), cy + rad + 4.0 * s), won, s);
            }
        }
        let hit = Rect::new(x(k) - step / 2.0, r.y, step, r.h);
        if hover.is_some_and(|h| hit.contains(h)) {
            let what = match (p.stars, p.lost) {
                (Some(w), _) => format!("freed, {w} star{}", if w == 1 { "" } else { "s" }),
                (None, true) => "the run ended here".into(),
                (None, false) if p.here => "next".into(),
                _ => "ahead".into(),
            };
            tip = Some((b, format!("Planet {}, {}: {}. {}", k + 1, p.name, p.slime, upper_first(&what))));
        }
    }
    tip
}

/// A freed planet's stars as three dots, centred on `at.0` with their tops
/// at `at.1`: gold for each won.
fn star_dots(c: &mut Canvas, at: (f32, f32), won: u8, s: f32) {
    let d = (3.2 * s).max(2.0);
    for j in 0..3u8 {
        let b = Rect::new(at.0 + (f32::from(j) - 1.0) * (d + 2.4 * s) - d / 2.0, at.1, d, d);
        c.rrect(b, d / 2.0, if j < won { [255, 196, 72, 255] } else { [255, 255, 255, 40] });
    }
}

/// An ended run's planets one a row (Look D, 11-24: the end of a run is a
/// summary, not a line): its number, name and slime, and its stars; in two
/// columns past six planets so sixteen still fit. Returns its height.
fn run_rows(c: &mut Canvas, stops: &[RunStop], r: Rect, s: f32) -> f32 {
    let cols = if stops.len() > 6 { 2 } else { 1 };
    let per = stops.len().div_ceil(cols);
    let (row, gap) = (21.0 * s, 18.0 * s);
    let cw = (r.w - gap * (cols - 1) as f32) / cols as f32;
    for (k, p) in stops.iter().enumerate() {
        let (col, i) = (k / per, k % per);
        let x = r.x + col as f32 * (cw + gap);
        let y = r.y + i as f32 * row;
        let ink = if p.stars.is_some() { TEXT } else if p.lost { BAD } else { MUTED };
        c.text(Weight::SemiBold, 13.0 * s, (x, y + 14.5 * s), Align::Left, &(k + 1).to_string(), MUTED);
        let name = format!("{}  {}", p.name, p.slime);
        let room = cw - 22.0 * s - 34.0 * s;
        let px = fit_px(c, &name, 13.5 * s, 10.0 * s, room);
        c.text(Weight::Medium, px, (x + 22.0 * s, y + 14.5 * s), Align::Left, &p.name, ink);
        let nw = c.atlas.measure(Weight::Medium, px, &format!("{}  ", p.name));
        c.text(Weight::Medium, px, (x + 22.0 * s + nw, y + 14.5 * s), Align::Left, &p.slime, MUTED);
        match (p.stars, p.lost) {
            (Some(w), _) => star_dots(c, (x + cw - 12.0 * s, y + 8.0 * s), w, s),
            (None, true) => {
                c.text(Weight::Medium, 12.0 * s, (x + cw, y + 14.5 * s), Align::Right, "lost", BAD);
            }
            _ => {}
        }
    }
    per as f32 * row
}

/// A strip's hover line in a small box under (or over) the bead `at`.
pub(crate) fn strip_tip(c: &mut Canvas, at: Rect, text: &str, s: f32) {
    let px = 13.5 * s;
    let w = c.atlas.measure(Weight::Medium, px, text) + 20.0 * s;
    let h = 26.0 * s;
    let sw = c.screen.0 as f32;
    let x = (at.x + at.w / 2.0 - w / 2.0).clamp(4.0 * s, sw - w - 4.0 * s);
    let below = at.bottom() + 10.0 * s + h < c.screen.1 as f32;
    let y = if below { at.bottom() + 10.0 * s } else { at.y - 10.0 * s - h };
    let b = Rect::new(x, y, w, h);
    c.shadow(b, 6.0 * s, 10.0 * s, 2.0 * s, SHADOW);
    c.panel(b, 6.0 * s, PANEL_TOP, PANEL_BOTTOM, 1.0, EDGE);
    c.text(Weight::Medium, px, (x + 10.0 * s, y + 17.5 * s), Align::Left, text, TEXT);
}

fn upper_first(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// The planet ahead drawn small (Look D, 11-21: with nothing picked the
/// shop's pane held three lines of words and was dark below them): its
/// ground in coarse cells, `w` across and `h` down, each the colour of
/// what most covers it (rock, water, the soil), and its crystals, the
/// slime's starts and the landing on top, as shares of the map (0 to 1).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Glance {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Rgba>,
    /// Each crystal's middle and radius, shares of the map's width.
    pub crystals: Vec<(f32, f32, f32)>,
    pub moulds: Vec<(f32, f32)>,
    pub landing: Option<(f32, f32)>,
}

/// The Options page's last tab, the key list (also F1 or ?).
const KEYS_TAB: &str = "Keys";

/// The tab `o` sits on.
fn tab_name(o: &Opt) -> &str {
    if o.tab.is_empty() { "Game" } else { &o.tab }
}

/// The page of a list `per` rows a page that holds row `at`, as the range
/// of rows it shows, and how many pages there are.
fn sheet_of(n: usize, per: usize, sheet: usize) -> (std::ops::Range<usize>, usize) {
    let per = per.max(1);
    let pages = n.div_ceil(per).max(1);
    let p = sheet.min(pages - 1);
    (p * per..((p + 1) * per).min(n), pages)
}

/// A row of the "what is new" list: a day's heading (its words, and
/// whether it heads new lines), or line `i`.
#[derive(Clone, Debug, PartialEq)]
enum NewsRow {
    Day(String, bool),
    Line(usize),
}

/// The list's rows: each run of lines of one day and one kind (new, or
/// on a build played here) under its heading.
fn news_rows(news: &[NewsLine]) -> Vec<NewsRow> {
    let mut rows = Vec::new();
    let mut i = 0;
    while i < news.len() {
        let (new, date) = (news[i].new, &news[i].date);
        let k = news[i..].iter().take_while(|l| l.new == new && l.date == *date).count();
        let said = if new { format!("{k} new") } else { format!("{k} played before") };
        rows.push(NewsRow::Day(format!("{}  ·  {said}", day_name(date)), new));
        rows.extend((i..i + k).map(NewsRow::Line));
        i += k;
    }
    rows
}

/// "2026-11-24" as "Tuesday 24 November"; the text itself if it is not a
/// date.
fn day_name(date: &str) -> String {
    let d: Vec<i32> = date.split('-').filter_map(|x| x.parse().ok()).collect();
    let [y, m, day] = d[..] else { return date.to_string() };
    if !(1..=12).contains(&m) {
        return date.to_string();
    }
    // Sakamoto's weekday, 0 Sunday.
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let yy = if m < 3 { y - 1 } else { y };
    let w = (yy + yy / 4 - yy / 100 + yy / 400 + T[(m - 1) as usize] + day).rem_euclid(7) as usize;
    const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    format!("{} {day} {}", DAYS[w], MONTHS[(m - 1) as usize])
}

/// The size `text` fits `max` pixels at: `px`, smaller down to `least`
/// (a tile's name shrinks before it is cut).
fn fit_px(c: &Canvas, text: &str, px: f32, least: f32, max: f32) -> f32 {
    let w = c.atlas.measure(Weight::SemiBold, px, text);
    if w <= max {
        px
    } else {
        (px * max / w).max(least)
    }
}

fn with_alpha(c: Rgba, a: f32) -> Rgba {
    [c[0], c[1], c[2], (c[3] as f32 * a.clamp(0.0, 1.0)) as u8]
}

/// What the player picked.
#[derive(Clone, Debug, PartialEq)]
pub enum StartEvent {
    Sandbox,
    /// The index into `missions`.
    Mission(usize),
    /// Open the map editor (`larder-edit`, #209).
    EditMaps,
    /// Start a roguelike run, or go back to the one under way.
    Run,
    /// The endless mode (2026-12-01): hold a beacon against waves.
    Endless,
    /// The gun range's armory (owner, 11-15 02:55Z: "a test environment
    /// ... where I can play with the guns and cards and bullets").
    Range,
    /// The gun range from a run's shop (the owner, 2026-12-01 21:02Z:
    /// "When started from the shop, you can only test the guns/cards in
    /// the shop"): the run's gear and the shelf's offers, free on a copy,
    /// against the planet ahead's slime (`Shop::to_range`).
    ShopRange,
    /// The slime viewer (2026-11-20, `viewer.rs` in the window: each slime
    /// and its events on demand, its looks and rules to tune).
    Viewer,
    /// Shop row `i` picked.
    Buy(usize),
    /// Shop row `i` (a bullet card) dragged to the carried gun's slot
    /// `slot`, 0 the first it fires (the owner, 20:32Z: "I don't see how
    /// to move cards around").
    Move(usize, usize),
    /// Every card on trial in the shop bought at once (the pane's Buy
    /// all, 12-05).
    BuyAll,
    /// Shop row `i`, a card on trial, taken off it (the pane's Put back).
    PutBack(usize),
    /// Land on the next planet.
    NextLevel,
    /// Give the run up.
    EndRun,
    /// A round on a new generated planet (`mould::levelgen`).
    RandomPlanet,
    /// Thing to try `i` ticked or unticked: the game remembers it.
    Tried(usize, bool),
    /// The thing done by the first key (as the game reads it) is pressed
    /// with the second from now on (`world::keys::bind`, a swap).
    Bind(KeyCode, KeyCode),
    /// Every key back to its default.
    ResetKeys,
    /// A new run on this seed (Past runs' "Play this run again", Direction
    /// 11-24: the same planets, maps and shop rolls).
    Replay(u64),
    /// The star map's pick: node `k` of the step ahead (`route::Node`),
    /// with its heat on or off; its shop comes next.
    Route(u8, bool),
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    Missions,
    Options,
    Keys,
    /// The run's shop.
    Shop,
    /// What the build holds: what is new, and the things to try.
    News,
    /// The runs that ended, and the best time on each planet (Direction
    /// 11-24).
    Runs,
    /// Each slime and threat met on this PC (Direction 11-24).
    Met,
    /// Field notes: each combo the game has seen happen in a fight on this
    /// PC, and blanks for the rest (2026-12-01).
    Notes,
    /// Your keys: each squad key, a click and a key press to move it
    /// (Direction 11-24, `world::keys`).
    Bind,
    /// The run's star map (2026-11-26, `stars.rs`): the route so far and
    /// the next planet to pick, before its shop.
    Stars,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Panel,
    Sandbox,
    Run,
    Endless,
    Range,
    Viewer,
    /// A run's shop's "Try in the gun range" (`StartEvent::ShopRange`).
    ShopRange,
    /// A shop row: a click picks it (the pane tells it), Enter buys it.
    Buy(usize),
    /// Shop row `i` bought or done at once (the pane's button, the gun
    /// range's tools).
    Do(usize),
    /// The pane's Buy all: every card on trial bought (12-05).
    BuyAll,
    /// The pane's Put back for shop row `i`, a card on trial.
    PutBack(usize),
    /// The tab row's "N on trial" (12-16): the cards on trial shown.
    Trying,
    /// The shop's tab `k`.
    ShopTab(usize),
    /// The bag's cards a page back or on (a bag fuller than its row).
    BagFlip(isize),
    /// An empty slot of the carried gun (a place to drop a card).
    Slot(usize),
    Next,
    EndRun,
    Campaign,
    Options,
    EditMaps,
    RandomPlanet,
    Quit,
    Back,
    Mission(usize),
    /// Option `i` one choice back or on.
    Turn(usize, isize),
    /// Option `i` set to its choice `k` (an Experiments card's button).
    Pick(usize, usize),
    /// Option `i`'s row: a click focuses it, Enter turns it on.
    Reset(usize),
    /// The "default X" under a changed option: a click resets it.
    Default(usize),
    ResetAll,
    /// The Options page's tab `k` (the last is the key list).
    Tab(usize),
    /// A paged list one page back or on (the key list; a tab or the
    /// mission list longer than the screen).
    Flip(isize),
    /// The main page's "What is new" row.
    Build,
    /// "What is new" line `i`: a click or the keyboard's row tells it in
    /// full beside the list.
    Line(usize),
    /// Thing to try `i`: a click or Enter ticks it.
    Try(usize),
    /// The build page's tab `k`: what is new, the things to try.
    NewsTab(usize),
    /// The main page's "Past runs" row.
    Runs,
    /// Past run `i` (newest first): a click or the keyboard's row tells
    /// it in full beside the list.
    PastRun(usize),
    /// The main page's "Slimes met" row.
    Met,
    Notes,
    /// Slime or threat `i` on the Slimes met page: the pane tells it.
    Seen(usize),
    /// The key list's "Change keys" button.
    Rebind,
    /// Key row `i` on the Change keys page: a click or Enter waits for
    /// the key to put it on.
    Bind(usize),
    /// Every key back to its default.
    ResetKeys,
    /// Past runs' "Play this run again": the run picked, anew on its seed.
    Replay,
    /// A planet on the star map that the route can go to: a click picks
    /// it (the pane tells it).
    Star(u8),
    /// The star map's heat switch for the planet picked.
    Heat,
}

pub struct StartMenu {
    pub title: String,
    pub missions: Vec<Entry>,
    pub options: Vec<Opt>,
    /// The key card's rows: key, what it does.
    pub keys: Vec<(String, String)>,
    pub page: Page,
    /// The main page offers "Edit maps" (the game has an editor to start).
    pub edit_maps: bool,
    /// The main page offers "Random planet" (the game makes planets).
    pub planets: bool,
    /// A line the game wants shown on the main page (such as why the map
    /// editor did not start).
    pub notice: Option<String>,
    /// The run's shop (the Shop page draws it).
    pub shop: Option<Shop>,
    /// The run's star map (the Stars page draws it), the planet picked on
    /// it and whether its heat is on.
    pub stars: Option<StarView>,
    star_pick: Option<u8>,
    heat: bool,
    /// Landing on the next planet (Direction 11-24, the time between
    /// planets): the planet's place, name and head start, drawn over the
    /// shop for the frames before the planet is built (its head start ran
    /// with the shop frozen under the pressed button).
    pub landing: Option<(String, String, String)>,
    /// What the build holds (the main page's row and corner, the News
    /// page); None draws neither.
    pub build: Option<BuildPage>,
    /// How many declared switches the plan allows at once (`MOST_OFF`),
    /// for the Experiments tab's count.
    pub most_off: usize,
    /// The runs that ended, newest first (`runs.txt`); empty hides the
    /// main page's "Past runs" row.
    pub runs: Vec<PastRun>,
    /// Each slime and threat, met or not (`Met`); empty hides the main
    /// page's "Slimes met" row.
    pub met: Vec<Met>,
    /// The Field notes page's combos (`Page::Notes`), filled as `met` is.
    pub notes: Vec<Met>,
    /// **Living card art** (2026-12-01): the card picked whose pane has
    /// room for its dish (`hot_card`, set as the shop draws; the hovered
    /// card until the store review, 12-16), and the row whose live dish the
    /// window has drawn into the canvas's live rows (`live_card`, set by
    /// the window), which the pane shows (`Canvas::live`).
    pub hot_card: Option<usize>,
    pub live_card: Option<usize>,
    /// The gun row's fused shot under the cursor (its rows, in slot
    /// order; empty: none), and the shot the live dish plays (take D,
    /// 2026-12-02): a strip under that shot's frame plays it.
    pub hot_shot: Vec<usize>,
    pub live_shot: Vec<usize>,
    /// The keys that can be moved, as the game reads them, and what each
    /// does (the Change keys page; empty hides its button).
    pub binds: Vec<(KeyCode, String)>,
    /// The row waiting for its new key, and why the last key pressed
    /// could not take it.
    binding: Option<usize>,
    /// A line for the hint's place on an inner page: why a key could not
    /// move, why a run cannot be played again now.
    note: Option<String>,
    /// The seed typed on the main page's Run row (digits; empty for a
    /// random run), which a new run takes (Direction 11-24).
    pub run_seed: String,
    /// The past run last picked (the one "Play this run again" plays).
    run_pick: usize,
    /// A run is under way: the main page's Run row goes back to it.
    pub run_live: bool,
    /// That run as the Run row's caption tells it (Look D, 11-24); the
    /// window sets it each frame.
    pub run_now: Option<RunView>,
    /// The run just ended: the Run row's caption is its summary until a
    /// new run starts.
    pub run_end: Option<RunView>,
    /// An endless game saved on quitting, as the Endless row's caption
    /// tells it (12-01); the window sets it as the menu opens.
    pub endless_saved: Option<String>,
    /// The shop's tab showing, whether the player has picked something
    /// on it (the pane tells the focused row; until then, the planet
    /// ahead), and the bag's page.
    shop_tab: usize,
    picked: bool,
    bag_sheet: usize,
    /// Every place on the shop's shelves this visit, in the order first
    /// seen, by tab (`shop::Shelved`): a bought offer keeps its place as
    /// a "Bought" tile, so nothing slides or resizes during a visit (the
    /// owner, 2026-12-16: "I don't like when the tiles change after you
    /// buy and the number of tiles decreases"). Noted by
    /// `settle_shelves` each time the shop is drawn, kept while the shop's
    /// heading (`shelf_visit`) stays the same.
    shelves: Vec<(String, Vec<shop::Shelved>)>,
    shelf_visit: String,
    /// The compare tab's offers (the store review's mock-up 3, 12-16), by
    /// their shelf key, in the order put in; cleared with `shelves`.
    compare: Vec<String>,
    /// "Give up the run" clicked once (the store review, 2026-12-16: one
    /// click beside Land ended the run): the next click on it gives up,
    /// any other click or page lets it go.
    give_up_armed: bool,
    /// Which row the keyboard is on, on this page.
    pub focus: usize,
    /// The page the key card goes back to.
    keys_from: Page,
    hover: Option<(f32, f32)>,
    pressed: Option<Hit>,
    /// Where the left button went down, for telling a drag from a click.
    press_at: Option<(f32, f32)>,
    /// The bullet card (shop row) being dragged.
    drag: Option<usize>,
    /// The carried gun's slots as last drawn, in firing order, and the
    /// bag's area (a gun card dropped there comes out).
    slot_rects: Vec<Rect>,
    bag: Option<Rect>,
    hits: Vec<(Rect, Hit)>,
    /// How far the page is scrolled (pixels), the most it can be (as last
    /// drawn), and the rows it scrolls in.
    scroll: f32,
    scroll_max: f32,
    body: Option<Rect>,
    /// Every hit as drawn, scrolled out of view or not (`reveal`).
    drawn: Vec<(Rect, Hit)>,
    /// The keyboard moved the focus: scroll it into view.
    follow: bool,
    /// The Options page's tab showing (the key list's is the last).
    opt_tab: usize,
    /// The page showing of a paged list, and how many it has, as last
    /// drawn.
    sheet: usize,
    sheets: usize,
    /// Rows a page of it, as last drawn.
    per: usize,
    /// The build page's tab showing (0 what is new, 1 the things to try),
    /// and the first row on each page of that tab as last drawn (a thing
    /// to try is as tall as its text, and what is new has its days'
    /// headings, so neither page has a fixed count).
    news_tab: usize,
    try_first: Vec<usize>,
}

/// The inner pages' header band and the hint line under them, UI units.
const HEAD: f32 = 56.0;
const FOOT: f32 = 44.0;

/// How far the pointer moves, held down on a card, before a click becomes
/// a drag (pixels).
const DRAG_FROM: f32 = 6.0;
/// A bullet card in the shop, UI units: half the 184 x 64 of the UI
/// review's landscape cards (owner, 11-15 17:41Z; 78 x 98 portrait before
/// that), stretched on the counter to fill its rows.
const CARD_W: f32 = 150.0;
const CARD_H: f32 = 50.0;

/// The gap between two buttons side by side in a main page row.
fn gap_x(s: f32) -> f32 {
    8.0 * s
}

impl StartMenu {
    pub fn new(title: &str, missions: Vec<Entry>, options: Vec<Opt>, keys: Vec<(String, String)>) -> Self {
        StartMenu { title: title.into(), missions, options, keys, page: Page::Main, edit_maps: false, planets: false, notice: None, shop: None, stars: None, star_pick: None, heat: false, landing: None, runs: Vec::new(), met: Vec::new(), notes: Vec::new(), hot_card: None, live_card: None, hot_shot: Vec::new(), live_shot: Vec::new(), run_live: false, run_now: None, run_end: None, endless_saved: None, shop_tab: 0, picked: false, bag_sheet: 0, shelves: Vec::new(), shelf_visit: String::new(), compare: Vec::new(), give_up_armed: false, focus: 0, keys_from: Page::Main, hover: None, pressed: None, press_at: None, drag: None, slot_rects: Vec::new(), bag: None, hits: Vec::new(), scroll: 0.0, scroll_max: 0.0, body: None, drawn: Vec::new(), follow: false, opt_tab: 0, sheet: 0, sheets: 1, per: 1, build: None, most_off: 3, news_tab: 0, try_first: Vec::new(), binds: Vec::new(), binding: None, note: None, run_seed: String::new(), run_pick: 0 }
    }

    /// The option named `key`.
    pub fn option(&self, key: &str) -> Option<&Opt> {
        self.options.iter().find(|o| o.key == key)
    }

    /// `key`'s value, if the player moved it off its default.
    pub fn changed(&self, key: &str) -> Option<&str> {
        self.option(key).filter(|o| !o.is_default()).map(|o| o.value())
    }

    pub fn show(&mut self, page: Page) {
        // (Back from Change keys keeps where the key list goes back to.)
        if page == Page::Keys && !matches!(self.page, Page::Keys | Page::Bind) {
            self.keys_from = self.page;
        }
        (self.binding, self.note) = (None, None);
        self.give_up_armed = false;
        self.page = page;
        self.focus = 0;
        (self.shop_tab, self.picked, self.bag_sheet) = (0, false, 0);
        self.scroll = 0.0;
        self.sheet = 0;
        self.news_tab = 0;
    }

    /// The build page's tab `k` (0 what is new, 1 the things to try).
    pub fn open_news_tab(&mut self, k: usize) {
        if self.page != Page::News {
            self.show(Page::News);
        }
        (self.news_tab, self.focus, self.sheet) = (k % 2, 0, 0);
    }

    /// The Options page's tabs: the options' own, in the order they come
    /// (an option with none is on the first, "Game"), then the key list.
    fn tabs(&self) -> Vec<String> {
        let mut t: Vec<String> = Vec::new();
        for o in &self.options {
            let n = tab_name(o);
            if !t.iter().any(|x| x == n) {
                t.push(n.to_string());
            }
        }
        t.push(KEYS_TAB.into());
        t
    }

    /// The options on the tab showing, by index.
    fn tab_opts(&self) -> Vec<usize> {
        let tabs = self.tabs();
        let Some(name) = tabs.get(self.opt_tab).filter(|n| *n != KEYS_TAB) else { return Vec::new() };
        (0..self.options.len()).filter(|&i| tab_name(&self.options[i]) == name).collect()
    }

    /// Shows the Options page's tab `k` (the last is the key list).
    /// Whether the page shows the Options tabs: Options, and the key list
    /// unless the shop or the campaign opened it (F1 there), whose Back
    /// goes back there.
    /// The main page's one row to the runs that ended and the slimes met
    /// (two tabs of one place, so the main page keeps its row count): Past
    /// runs once a run has ended, else Slimes met once there is a list.
    fn record_row(&self) -> Option<Hit> {
        if !self.runs.is_empty() {
            Some(Hit::Runs)
        } else {
            (!self.met.is_empty()).then_some(Hit::Met)
        }
    }

    /// The Record's tabs that have something to show, in order: Past runs,
    /// Slimes met, Field notes (shown as tabs once two have).
    fn record_tabs(&self) -> Vec<(Page, Hit)> {
        [(Page::Runs, Hit::Runs, !self.runs.is_empty()), (Page::Met, Hit::Met, !self.met.is_empty()), (Page::Notes, Hit::Notes, !self.notes.is_empty())].into_iter().filter(|t| t.2).map(|t| (t.0, t.1)).collect()
    }

    /// The Record's next tab after this page, round to the first (Tab).
    fn next_record(&self) -> Option<Page> {
        let tabs = self.record_tabs();
        let i = tabs.iter().position(|t| t.0 == self.page)?;
        (tabs.len() > 1).then(|| tabs[(i + 1) % tabs.len()].0)
    }

    fn tabbed(&self) -> bool {
        self.page == Page::Options || (self.page == Page::Keys && matches!(self.keys_from, Page::Main | Page::Options))
    }

    fn open_tab(&mut self, k: usize) {
        let n = self.tabs().len();
        let k = k % n;
        if k + 1 == n {
            if self.page != Page::Keys {
                self.show(Page::Keys);
                // A tab of Options: Back leaves Options.
                self.keys_from = Page::Main;
            }
        } else {
            if self.page != Page::Options {
                self.show(Page::Options);
            }
            self.opt_tab = k;
            self.focus = 0;
            self.sheet = 0;
        }
    }

    /// The mouse wheel: a page taller than the window scrolls (`notches`
    /// up is positive, as the window gives them).
    pub fn wheel(&mut self, notches: i32) {
        // A paged list that fits its page (what is new, the options, the
        // keys) turns a page a notch, toward the end as the wheel rolls
        // down (Milestone 1 test 6, 11-22: the 169 lines of what is new
        // took the wheel and did nothing, eight pages behind a small
        // pager in the corner).
        if self.scroll_max <= 0.0 && self.sheets > 1 && self.page != Page::Shop {
            // (Held at the ends, not round them as the pager's buttons go.)
            let to = (self.sheet as i64 - notches as i64).clamp(0, self.sheets as i64 - 1);
            if to != self.sheet as i64 {
                self.flip((to - self.sheet as i64) as isize);
            }
            return;
        }
        let step = 90.0 * self.body.map_or(1.0, |b| (b.h / 600.0).max(0.5));
        self.scroll = (self.scroll - notches as f32 * step).clamp(0.0, self.scroll_max);
    }

    /// Scrolls so `hit`, as last drawn, is in view (the tests; the
    /// keyboard's focus follows by itself). Draw again to see it there.
    #[cfg(test)]
    fn reveal(&mut self, hit: Hit) {
        // On a paged list (Options, the campaign) the page that holds it:
        // the keyboard's row picks the page, so it takes the focus (and an
        // option's tab opens).
        if !self.drawn.iter().any(|(_, h)| *h == hit) {
            // (On the shop, the tab that holds it.)
            if let (Page::Shop, Hit::Buy(i)) = (self.page, hit) {
                if let Some(k) = self.shop_tabs().iter().position(|t| t.rows.contains(&i)) {
                    if k != self.shop_tab {
                        self.open_shop_tab(k);
                    }
                }
            }
            if let (Page::Options, Hit::Reset(i)) = (self.page, hit) {
                if let Some(k) = self.options.get(i).and_then(|o| self.tabs().iter().position(|t| t == tab_name(o))) {
                    self.opt_tab = k;
                }
            }
            if let Some(k) = self.rows().iter().position(|&h| h == hit) {
                self.focus = k;
                // (The shop's bag turns to it, as for the keyboard.)
                self.follow = true;
            }
        }
        if let Some(r) = self.drawn.iter().find(|(_, h)| *h == hit).map(|(r, _)| *r) {
            self.scroll_to(r);
        }
    }

    fn scroll_to(&mut self, r: Rect) {
        let Some(b) = self.body else { return };
        let pad = 12.0 * (b.h / 600.0).clamp(0.5, 3.0);
        if r.bottom() > b.bottom() {
            self.scroll += r.bottom() - b.bottom() + pad;
        } else if r.y < b.y {
            self.scroll -= b.y - r.y + pad;
        }
        self.scroll = self.scroll.clamp(0.0, self.scroll_max.max(self.scroll));
    }

    /// Shop row `i`'s slot in the carried gun (0 fires first), if it is
    /// a card in the gun, and how many cards the gun holds.
    fn slot_of(&self, i: usize) -> (Option<usize>, usize) {
        let Some(shop) = &self.shop else { return (None, 0) };
        let on: Vec<usize> = shop.rows.iter().enumerate().filter(|(_, r)| r.area == ShopArea::Cards && r.on).map(|(k, _)| k).collect();
        (on.iter().position(|&k| k == i), on.len())
    }

    /// Where a card dragged from shop row `i` and let go at `p` goes: a
    /// slot moves it there (a bag card goes in at that slot); a gun card
    /// let go anywhere off the gun's slots comes out (a tried one back to
    /// the shelf: the owner, 12-11, "it should be easy to take test
    /// cards/bullet out of you gun"; until then only a drop on the bag
    /// took one out); its own slot, or a bag card off the gun, nothing.
    fn drop_at(&self, i: usize, p: (f32, f32)) -> Option<StartEvent> {
        let (from, _) = self.slot_of(i);
        // (The slots keep their places in the list, so `k` is the slot's
        // own number: when the shop scrolled, dropping only those in view
        // once moved a card to the wrong slot. It no longer scrolls.)
        if let Some(k) = self.slot_rects.iter().position(|r| r.contains(p)) {
            return (from != Some(k)).then_some(StartEvent::Move(i, k));
        }
        // A near miss on the gun's own row (between two slots, just past
        // one) is no drop: only off the gun takes a card out.
        let row = self.slot_rects.iter().fold(None, |u: Option<Rect>, r| {
            Some(u.map_or(*r, |u| {
                let (x, y) = (u.x.min(r.x), u.y.min(r.y));
                Rect::new(x, y, u.right().max(r.right()) - x, u.bottom().max(r.bottom()) - y)
            }))
        });
        if row.is_some_and(|u| u.inset(-12.0).contains(p)) {
            return None;
        }
        from.is_some().then_some(StartEvent::Buy(i))
    }

    /// The rows the keyboard walks on this page, top to bottom.
    fn rows(&self) -> Vec<Hit> {
        match self.page {
            // (No Keys row since 11-15: the key list is Options' last tab,
            // and F1 or ? opens it from anywhere.)
            Page::Main => [Hit::Run, Hit::Endless, Hit::Sandbox, Hit::Campaign].into_iter().chain(self.planets.then_some(Hit::RandomPlanet)).chain([Hit::Range, Hit::Viewer]).chain(self.record_row()).chain(self.build.is_some().then_some(Hit::Build)).chain([Hit::Options]).chain(self.edit_maps.then_some(Hit::EditMaps)).chain([Hit::Quit]).collect(),
            Page::Missions => (0..self.missions.len()).map(Hit::Mission).chain([Hit::Back]).collect(),
            Page::Options => self.tab_opts().into_iter().map(Hit::Reset).chain([Hit::ResetAll, Hit::Back]).collect(),
            Page::Keys if !self.binds.is_empty() => vec![Hit::Rebind, Hit::Back],
            Page::Keys => vec![Hit::Back],
            Page::Bind => (0..self.binds.len()).map(Hit::Bind).chain([Hit::ResetKeys, Hit::Back]).collect(),
            Page::Shop => self.shop_rows(),
            Page::News => {
                let b = self.build.as_ref();
                let n = b.map_or(0, |b| if self.news_tab == 0 { b.news.len() } else { b.to_try.len() });
                (0..n).map(|i| if self.news_tab == 0 { Hit::Line(i) } else { Hit::Try(i) }).chain([Hit::Back]).collect()
            }
            Page::Runs => (0..self.runs.len()).map(Hit::PastRun).chain([Hit::Replay, Hit::Back]).collect(),
            Page::Met => (0..self.met.len()).map(Hit::Seen).chain([Hit::Back]).collect(),
            Page::Notes => (0..self.notes.len()).map(Hit::Seen).chain([Hit::Back]).collect(),
            Page::Stars => self.star_rows(),
        }
    }

    fn back(&mut self) {
        if self.page == Page::Shop {
            // A refused buy's notice stays in the shop.
            self.notice = None;
        }
        let to = match self.page {
            Page::Keys => self.keys_from,
            Page::Bind => Page::Keys,
            _ => Page::Main,
        };
        let from = self.page;
        self.show(to);
        if from == Page::Bind {
            self.focus = self.rows().iter().position(|&h| h == Hit::Rebind).unwrap_or(0);
        }
        // Back on the main page, on the row that led away.
        if to == Page::Main {
            let led = match from {
                Page::Missions => Hit::Campaign,
                Page::Options => Hit::Options,
                Page::Keys | Page::Bind => Hit::Options,
                Page::Shop if self.shop.as_ref().is_some_and(|s| s.range) => Hit::Range,
                Page::Shop => Hit::Run,
                Page::News => Hit::Build,
                Page::Runs => Hit::Runs,
                Page::Met | Page::Notes => self.record_row().unwrap_or(Hit::Met),
                Page::Main | Page::Stars => Hit::Run,
            };
            self.focus = self.rows().iter().position(|&h| h == led).unwrap_or(0);
        }
    }

    /// What a hit does; a round picked comes back.
    fn act(&mut self, h: Hit) -> Option<StartEvent> {
        let armed = std::mem::take(&mut self.give_up_armed);
        match h {
            Hit::Sandbox => return Some(StartEvent::Sandbox),
            Hit::Run => {
                // A new run (or back to this one): the last one's summary goes.
                self.run_end = None;
                return Some(StartEvent::Run);
            }
            Hit::Range => return Some(StartEvent::Range),
            Hit::ShopRange => return Some(StartEvent::ShopRange),
            Hit::Endless => return Some(StartEvent::Endless),
            Hit::Viewer => return Some(StartEvent::Viewer),
            // (A new try: the game says again if it can't be done.)
            Hit::Buy(i) | Hit::Do(i) => {
                self.notice = None;
                return Some(StartEvent::Buy(i));
            }
            Hit::BuyAll => return Some(StartEvent::BuyAll),
            Hit::PutBack(i) => return Some(StartEvent::PutBack(i)),
            Hit::Trying => self.show_trying(),
            // The Owned drawer's button again shuts it (12-16).
            Hit::ShopTab(k) if k == self.shop_tab && self.shop_tabs().get(k).is_some_and(|t| t.kind == shop::TabKind::Owned) => self.open_shop_tab(0),
            Hit::ShopTab(k) => self.open_shop_tab(k),
            Hit::BagFlip(by) => self.bag_sheet = (self.bag_sheet as isize + by).max(0) as usize,
            Hit::Slot(_) => {}
            Hit::Next if self.page == Page::Stars => return self.star_pick.map(|k| StartEvent::Route(k, self.heat)),
            Hit::Next => return Some(StartEvent::NextLevel),
            Hit::Star(k) => self.pick_star(k),
            Hit::Heat => self.heat = !self.heat,
            // Giving up a run takes two clicks (the store review,
            // 2026-12-16): the first arms the button, which says so.
            // Leaving the gun range or the loadout panel takes one.
            Hit::EndRun if self.give_up_asks() && !armed => self.give_up_armed = true,
            Hit::EndRun => return Some(StartEvent::EndRun),
            Hit::Campaign => self.show(Page::Missions),
            Hit::Options => self.show(Page::Options),
            Hit::Quit => return Some(StartEvent::Quit),
            Hit::EditMaps => return Some(StartEvent::EditMaps),
            Hit::RandomPlanet => return Some(StartEvent::RandomPlanet),
            Hit::Back => self.back(),
            Hit::Mission(i) => return Some(StartEvent::Mission(i)),
            Hit::Turn(i, by) => {
                self.options[i].turn(by);
                // The row turned takes the focus, so the note beside the
                // list is the one for it.
                if let Some(k) = self.rows().iter().position(|&r| r == Hit::Reset(i)) {
                    self.focus = k;
                }
            }
            // On the keyboard, Enter on an option's row turns it on.
            Hit::Reset(i) => self.options[i].turn(1),
            // Every rule back, the UI size and the volume kept (the
            // player's choices, not rules).
            Hit::ResetAll => {
                for o in self.options.iter_mut().filter(|o| !(matches!(o.key.as_str(), "ui" | "volume" | "music" | "shake" | "detail" | "frames") || o.key.starts_with("mix_"))) {
                    o.at = o.default;
                }
            }
            Hit::Default(i) => self.options[i].at = self.options[i].default,
            Hit::Pick(i, k) => {
                self.options[i].at = k.min(self.options[i].choices.len() - 1);
                if let Some(k) = self.rows().iter().position(|&r| r == Hit::Reset(i)) {
                    self.focus = k;
                }
            }
            Hit::Tab(k) => self.open_tab(k),
            Hit::Flip(by) => self.flip(by),
            Hit::Build => self.show(Page::News),
            Hit::Runs => self.show(Page::Runs),
            // (A run's row only takes the focus: `button`.)
            Hit::PastRun(i) => self.run_pick = i,
            Hit::Replay => {
                let r = self.runs.get(self.run_pick)?;
                if self.run_live {
                    self.note = Some("A run is under way: finish it or give it up first, then play this one again".into());
                    return None;
                }
                return Some(StartEvent::Replay(r.seed));
            }
            Hit::Met => self.show(Page::Met),
            Hit::Notes => self.show(Page::Notes),
            Hit::Seen(_) => {}
            Hit::NewsTab(k) => self.open_news_tab(k),
            // (A line's row only takes the focus: `button`.)
            Hit::Line(_) => {}
            Hit::Try(i) => {
                let t = self.build.as_mut().and_then(|b| b.to_try.get_mut(i))?;
                t.tried = !t.tried;
                let now = t.tried;
                if let Some(k) = self.rows().iter().position(|&r| r == Hit::Try(i)) {
                    self.focus = k;
                }
                return Some(StartEvent::Tried(i, now));
            }
            Hit::Rebind => self.show(Page::Bind),
            Hit::Bind(i) => {
                (self.binding, self.note) = (Some(i), None);
                if let Some(k) = self.rows().iter().position(|&r| r == Hit::Bind(i)) {
                    self.focus = k;
                }
            }
            Hit::ResetKeys => {
                (self.binding, self.note) = (None, None);
                return Some(StartEvent::ResetKeys);
            }
            Hit::Panel => {}
        }
        None
    }

    /// A paged list one page back or on (wrapping). Where the page follows
    /// the keyboard (the options, the missions), the focus goes to the new
    /// page's first row.
    fn flip(&mut self, by: isize) {
        let n = self.sheets.max(1) as isize;
        self.sheet = (self.sheet as isize + by).rem_euclid(n) as usize;
        if matches!(self.page, Page::Options | Page::Missions | Page::Shop | Page::Runs | Page::Bind) {
            self.focus = self.sheet * self.per.max(1);
        } else if matches!(self.page, Page::News | Page::Met | Page::Notes) {
            // (Both tabs page by height, and the slimes met by rows of
            // tiles: each page's first row, kept by the page as it draws.)
            self.focus = self.try_first.get(self.sheet).copied().unwrap_or(0);
        }
    }

    /// Esc (or a right click) on the gun range's armory: back to the
    /// range, not to the main page.
    fn leaves_armory(&self) -> bool {
        self.page == Page::Shop && self.shop.as_ref().is_some_and(|s| s.range || s.field)
    }

    /// "Give up the run" asks for a second click: on the star map, and in
    /// a run's shop between planets (not the range's way out, nor the
    /// loadout panel's).
    pub(super) fn give_up_asks(&self) -> bool {
        match self.page {
            Page::Stars => true,
            Page::Shop => self.shop.as_ref().is_some_and(|s| !s.range && !s.field && !s.from_shop),
            _ => false,
        }
    }

    pub fn moved(&mut self, p: Option<(f32, f32)>) {
        self.hover = p;
        // Held down on a bullet card and moved: a drag.
        if let (None, Some(Hit::Buy(i)), Some(a), Some(p)) = (self.drag, self.pressed, self.press_at, p) {
            let card = self.page == Page::Shop && self.shop.as_ref().is_some_and(|s| s.rows.get(i).is_some_and(|r| r.area == ShopArea::Cards));
            if card && (p.0 - a.0).hypot(p.1 - a.1) > DRAG_FROM {
                self.drag = Some(i);
            }
        }
    }

    /// The cursor is over something a click works on (a button, a row, a
    /// card), not only a panel: the window lights its cursor.
    pub fn over_button(&self) -> bool {
        self.hover.and_then(|p| self.hit(p)).is_some_and(|h| h != Hit::Panel)
    }

    fn hit(&self, p: (f32, f32)) -> Option<Hit> {
        // Last drawn is on top.
        self.hits.iter().rev().find(|(r, _)| r.contains(p)).map(|&(_, h)| h)
    }

    /// A mouse button: a click is a press and a release on the same thing.
    pub fn button(&mut self, b: Button, pressed: bool) -> Vec<StartEvent> {
        if b != Button::Left {
            // A right click on a card, gun or turret of the shop puts it in
            // the compare tab or takes it out (the store review, 12-16); on
            // any other of its rows it does nothing (it went back, a step
            // too far from a row aimed at); anywhere else it goes back, as
            // before.
            if b == Button::Right && pressed && self.page == Page::Shop {
                if let Some(Hit::Buy(i)) = self.hover.and_then(|p| self.hit(p)) {
                    self.toggle_compare(i);
                    return Vec::new();
                }
            }
            if b == Button::Right && pressed && self.page != Page::Main {
                if self.leaves_armory() {
                    return vec![StartEvent::NextLevel];
                }
                self.back();
            }
            return Vec::new();
        }
        let hit = self.hover.and_then(|p| self.hit(p));
        if pressed {
            self.pressed = hit;
            self.press_at = self.hover;
            self.drag = None;
            return Vec::new();
        }
        let was = self.pressed.take();
        self.press_at = None;
        if let Some(i) = self.drag.take() {
            return self.hover.and_then(|p| self.drop_at(i, p)).into_iter().collect();
        }
        match hit {
            Some(h) if was == Some(h) => {
                // A row clicked takes the focus: its arrows turn it, its
                // "default" line resets it. (A click on the row reset it,
                // so one stray click took a 200% UI back to 100%: the
                // review, 11-15.)
                let h = match h {
                    Hit::Reset(i) => {
                        if let Some(k) = self.rows().iter().position(|&r| r == Hit::Reset(i)) {
                            self.focus = k;
                        }
                        return Vec::new();
                    }
                    Hit::Default(i) => {
                        self.options[i].at = self.options[i].default;
                        return Vec::new();
                    }
                    Hit::Line(_) => {
                        if let Some(k) = self.rows().iter().position(|&r| r == h) {
                            self.focus = k;
                        }
                        return Vec::new();
                    }
                    // A shop row clicked is picked: the pane tells it and
                    // its button (or Enter) buys it (Shop B, 11-15: a click
                    // bought at once, and the box telling what was bought
                    // had often scrolled away).
                    Hit::Buy(_) if self.page == Page::Shop => {
                        self.pick_row(h);
                        return Vec::new();
                    }
                    Hit::Trying => {
                        self.show_trying();
                        return Vec::new();
                    }
                    h => h,
                };
                self.act(h).into_iter().collect()
            }
            _ => Vec::new(),
        }
    }

    /// A key press.
    pub fn key(&mut self, code: KeyCode, pressed: bool) -> Vec<StartEvent> {
        if !pressed {
            return Vec::new();
        }
        let rows = self.rows();
        self.focus = self.focus.min(rows.len().saturating_sub(1));
        let row = rows.get(self.focus).copied();
        self.follow = true;
        // On the main page's Run row, before a run is under way, digits
        // type the new run's seed and Backspace takes one back (Direction
        // 11-24: blank is a random run).
        if self.page == Page::Main && row == Some(Hit::Run) && !self.run_live {
            if let Some(d) = digit(code) {
                let more = format!("{}{d}", self.run_seed);
                if more.parse::<u64>().is_ok() {
                    self.run_seed = more;
                }
                return Vec::new();
            }
            if code == KeyCode::Backspace {
                self.run_seed.pop();
                return Vec::new();
            }
        }
        // Waiting for a new key: Esc lets the row go, a key that can move
        // takes it, any other says why not.
        if let (Page::Bind, Some(i)) = (self.page, self.binding) {
            if code == KeyCode::Escape {
                self.binding = None;
                return Vec::new();
            }
            let Some(&(meant, _)) = self.binds.get(i) else {
                self.binding = None;
                return Vec::new();
            };
            if super::keys::FREE.contains(&code) {
                self.binding = None;
                return vec![StartEvent::Bind(meant, code)];
            }
            let name = super::ui::raw_key_name(code).unwrap_or_else(|| format!("{code:?}").trim_start_matches("Digit").to_string());
            self.note = Some(format!("{name} stays as it is: a key can move to a letter, [, ] or `"));
            return Vec::new();
        }
        match code {
            KeyCode::F1 | KeyCode::Slash => {
                if self.page == Page::Keys {
                    self.back();
                } else {
                    self.show(Page::Keys);
                }
            }
            KeyCode::Escape if self.leaves_armory() => return vec![StartEvent::NextLevel],
            // The star map: H the heat switch, Enter on a planet flies there.
            KeyCode::KeyH if self.page == Page::Stars => self.heat = !self.heat,
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space if self.page == Page::Stars && matches!(row, Some(Hit::Star(_))) => {
                if let Some(Hit::Star(k)) = row {
                    self.pick_star(k);
                    return vec![StartEvent::Route(k, self.heat)];
                }
            }
            KeyCode::Tab if self.tabbed() => {
                let at = if self.page == Page::Keys { self.tabs().len() - 1 } else { self.opt_tab };
                self.open_tab(at + 1);
            }
            KeyCode::Tab if self.page == Page::News => self.open_news_tab(self.news_tab + 1),
            KeyCode::Tab if matches!(self.page, Page::Runs | Page::Met | Page::Notes) && self.next_record().is_some() => {
                if let Some(p) = self.next_record() {
                    self.show(p);
                }
            }
            // C on the shop's row the keyboard is on: into the compare tab
            // or out of it (12-16).
            KeyCode::KeyC if self.page == Page::Shop => {
                if let Some(Hit::Buy(i)) = row {
                    self.toggle_compare(i);
                }
            }
            // The shop's tabs: Tab goes round, 1 to 9 pick one.
            KeyCode::Tab if self.page == Page::Shop => self.open_shop_tab(self.shop_tab + 1),
            _ if self.page == Page::Shop && digit(code).is_some_and(|n| n >= 1 && n <= self.shop_tabs().len()) => {
                self.open_shop_tab(digit(code).unwrap_or(1) - 1);
            }
            // The shop's first arrow or Enter picks the row the keyboard is
            // on (the tab's first), rather than passing it or buying it
            // unseen.
            KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::KeyW | KeyCode::KeyS | KeyCode::KeyA | KeyCode::KeyD | KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space
                if self.page == Page::Shop && !self.picked =>
            {
                self.picked = true;
            }
            KeyCode::PageUp | KeyCode::PageDown => self.flip(if code == KeyCode::PageUp { -1 } else { 1 }),
            KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::KeyA | KeyCode::KeyD if matches!(self.page, Page::Keys | Page::Runs | Page::Bind) || (matches!(self.page, Page::Met | Page::Notes) && self.sheets > 1) || (self.page == Page::News && self.news_tab == 0) => {
                self.flip(if matches!(code, KeyCode::ArrowLeft | KeyCode::KeyA) { -1 } else { 1 });
            }
            KeyCode::Escape | KeyCode::Backspace if code == KeyCode::Escape || self.page != Page::Options => {
                if self.page != Page::Main {
                    self.back();
                }
            }
            KeyCode::Backspace => {
                if let Some(Hit::Reset(i)) = row {
                    self.options[i].at = self.options[i].default;
                }
            }
            KeyCode::ArrowUp | KeyCode::KeyW => self.focus = (self.focus + rows.len() - 1) % rows.len(),
            KeyCode::ArrowDown | KeyCode::KeyS => self.focus = (self.focus + 1) % rows.len(),
            KeyCode::ArrowLeft | KeyCode::KeyA if self.page == Page::Shop => self.focus = (self.focus + rows.len() - 1) % rows.len(),
            KeyCode::ArrowRight | KeyCode::KeyD if self.page == Page::Shop => self.focus = (self.focus + 1) % rows.len(),
            KeyCode::ArrowLeft | KeyCode::ArrowRight | KeyCode::KeyA | KeyCode::KeyD => {
                if let Some(Hit::Reset(i)) = row {
                    self.options[i].turn(if matches!(code, KeyCode::ArrowLeft | KeyCode::KeyA) { -1 } else { 1 });
                }
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                if let Some(h) = row {
                    return self.act(h).into_iter().collect();
                }
            }
            // A card in the gun one slot sooner (Q) or later (E); the
            // focus goes with it (the gun's cards are walked in slot
            // order, `shop_rows`).
            KeyCode::KeyQ | KeyCode::KeyE if self.page == Page::Shop => {
                if let Some(Hit::Buy(i)) = row {
                    if let (Some(k), n) = self.slot_of(i) {
                        let to = if code == KeyCode::KeyQ { k.checked_sub(1) } else { Some(k + 1).filter(|&t| t < n) };
                        if let Some(to) = to {
                            self.focus = self.focus + to - k;
                            return vec![StartEvent::Move(i, to)];
                        }
                    }
                }
            }
            _ => {
                if self.page == Page::Missions {
                    if let Some(n) = digit(code).filter(|&n| n >= 1 && n <= self.missions.len()) {
                        return vec![StartEvent::Mission(n - 1)];
                    }
                }
            }
        }
        Vec::new()
    }

    /// Draws the page on `c` (cleared by the caller).
    pub fn draw(&mut self, c: &mut Canvas) {
        let (sw, sh) = (c.screen.0 as f32, c.screen.1 as f32);
        // The UI size (`UiSize::px`) on every page, and a page taller than
        // the window scrolls (the wheel; the keyboard's focus is kept in
        // view) under its title and over its hint and buttons. Until 11-15
        // each page was held down to what fitted the window's height
        // (`sh / held`: the options page at 1080 lines drew at 0.85 whatever
        // the size, the key card too, and the shop and the gun range's
        // armory shrank to fit, to about 0.6), so the owner found Ctrl +
        // changed nothing there: "Changing the UI /text percentage increase
        // does do what it should the menus are unaffected. The gun range is
        // unaffected (I cannot read any of the text)" (11-15 07:56Z).
        let s = c.ui.px(c.screen);
        let s = (s * 20.0 + 1e-3).floor() / 20.0;
        self.hits.clear();
        // The inner pages (Options and its key list, the campaign) span the
        // screen under a one-line header, with no title: all three
        // researchers on the owner's "Having to scroll is horrible" (11-15
        // 17:31Z) found the title and its line repeated on every page took
        // 130 to 220 of the 565 units a 1080-line screen has at 200%
        // (`Reports/menu-layout-research-2026-11-15/`).
        let inner = matches!(self.page, Page::Options | Page::Keys | Page::Missions | Page::News | Page::Runs | Page::Met | Page::Notes | Page::Bind);
        // A shade down the left, fading out, so the panel reads over the
        // dish; the shop and the inner pages span the screen, so they dim
        // all of it.
        if self.page == Page::Shop || inner {
            // The shop darker (Look D, 11-20): its gun and bag rows sit on
            // the dimmed planet with no panel, and at 150 a crystal behind
            // them read brighter than an empty slot's text.
            // The inner pages at 185 (150 until Look D, 11-24): at 4K
            // their panels end a fifth short of the right edge, and a fed
            // slime's gold there outshone the text beside it.
            let a = if self.page == Page::Shop { 215 } else { 185 };
            c.rrect(Rect::new(0.0, 0.0, sw, sh), 0.0, [4, 6, 8, a]);
        }
        let shade_w = (720.0 * s).min(sw);
        // (Forty thin steps: twelve showed as bands on the 1600-wide shot.)
        // Side by side, each the alpha of the forty stacked layers that
        // once covered it (`shade_steps`): stacked, every layer spanned
        // the screen's height and the canvas walked ~430,000 tile entries
        // a frame on this page at 4K (Look, 11-24, counted for Engine).
        let steps = shade_steps(40, |f| (9.0 * (1.0 - f)) as u8 + 2);
        for (k, &a) in steps.iter().enumerate() {
            // On whole pixels, edge to edge (11-28: with half a pixel of
            // overlap each seam was covered twice and the menu's dish
            // showed a dark vertical line every 18 px at 1536 wide).
            let (x0, x1) = ((shade_w * (1.0 - (k + 1) as f32 / 40.0)).round(), (shade_w * (1.0 - k as f32 / 40.0)).round());
            if x1 > x0 {
                c.rrect(Rect::new(x0, 0.0, x1 - x0, sh), 0.0, [4, 6, 8, a]);
            }
        }
        // The main page's title and its foot hint over a dish that fills the
        // window (`menu_camera`, 11-20): a shade down from the top and up
        // from the foot, so a crystal under the title does not wash it out.
        if self.page == Page::Main {
            let (top_h, foot_h) = (130.0 * s, 60.0 * s);
            // Side by side as the left shade (`shade_steps`).
            for (k, &a) in shade_steps(24, |f| (7.0 * (1.0 - f)) as u8 + 1).iter().enumerate() {
                // Whole pixels, edge to edge, as the left shade.
                let (near, far) = ((1.0 - (k + 1) as f32 / 24.0), (1.0 - k as f32 / 24.0));
                let (t0, t1) = ((top_h * near).round(), (top_h * far).round());
                let (f0, f1) = ((sh - foot_h * far).round(), (sh - foot_h * near).round());
                if t1 > t0 {
                    c.rrect(Rect::new(0.0, t0, sw, t1 - t0), 0.0, [4, 6, 8, a]);
                }
                if f1 > f0 {
                    c.rrect(Rect::new(0.0, f0, sw, f1 - f0), 0.0, [4, 6, 8, a]);
                }
            }
        }
        // The shop and the gun range's armory: one screen of their own
        // (`shop.rs`, Shop B), never scrolled.
        if self.page == Page::Shop {
            let rows = self.rows();
            let focus = rows.get(self.focus.min(rows.len().saturating_sub(1))).copied();
            (self.scroll, self.scroll_max, self.body) = (0.0, 0.0, None);
            self.shop_page(c, s, focus);
            self.drawn = self.hits.clone();
            if let Some((kicker, title, line)) = &self.landing {
                landing_card(c, kicker, title, line, s);
            }
            return;
        }
        // The star map: one screen of its own too (`stars.rs`).
        if self.page == Page::Stars {
            let rows = self.rows();
            let focus = rows.get(self.focus.min(rows.len().saturating_sub(1))).copied();
            (self.scroll, self.scroll_max, self.body) = (0.0, 0.0, None);
            self.stars_page(c, s, focus);
            self.drawn = self.hits.clone();
            return;
        }
        let x = if inner { 40.0 * s } else { 48.0 * s };
        let w = (560.0 * s).min(sw - 2.0 * x);
        if self.page == Page::Main {
            // The title on the main page only, and smaller (44 at 96 until
            // 11-15, with the rows from 160: the list ran under the hint at
            // 200%; the owner picked menu A, names with one caption box).
            wordmark(c, &self.title, (x, 64.0 * s), 40.0 * s, s);
            c.text(Weight::Medium, 15.0 * s, (x + 2.0 * s, 90.0 * s), Align::Left, "A slime that grows, feeds and fights back", MUTED);
        }
        let top = if inner { HEAD * s + 16.0 * s } else { 100.0 * s };
        let rows = self.rows();
        let focus = rows.get(self.focus.min(rows.len().saturating_sub(1))).copied();
        // The rows the page scrolls in: under the title, over the hint.
        let foot = FOOT * s;
        let body = Rect::new(0.0, top - 4.0 * s, sw, (sh - foot - top + 4.0 * s).max(1.0));
        self.body = Some(body);
        self.scroll = self.scroll.clamp(0.0, self.scroll_max);
        let at = top - self.scroll;
        c.clip = Some((body.y, body.bottom()));
        let bottom = match self.page {
            Page::Main => self.main_page(c, x, at, w, s, focus),
            Page::Missions => self.missions_page(c, x, at, w, s, focus),
            Page::Options => self.options_page(c, x, at, w, s, focus),
            Page::Keys => self.keys_page(c, x, at, w, s),
            Page::Bind => self.bind_page(c, x, at, s, focus),
            Page::News if self.news_tab == 0 => self.news_page(c, x, at, s, focus),
            Page::News => self.try_page(c, x, at, s, focus),
            Page::Runs => self.runs_page(c, x, at, s, focus),
            Page::Met => self.met_page(c, x, at, s, focus),
            Page::Notes => self.notes_page(c, x, at, s, focus),
            // (Their own frames, above.)
            Page::Shop | Page::Stars => at,
        };
        c.clip = None;
        self.scroll_max = (bottom + self.scroll + 12.0 * s - body.bottom()).max(0.0);
        // The keyboard's row into view (seen the next frame).
        if std::mem::take(&mut self.follow) {
            if let Some(r) = focus.and_then(|h| self.rect_of(h)) {
                self.scroll_to(r);
            }
        }
        // What scrolled out of the rows cannot be clicked; what is partly
        // in, only there.
        self.drawn = self.hits.clone();
        self.hits.retain_mut(|(r, _)| {
            let (y0, y1) = (r.y.max(body.y), r.bottom().min(body.bottom()));
            r.y = y0;
            r.h = y1 - y0;
            r.h > 0.0
        });
        // The header over the body, and a paged list's pager at the right
        // of the foot, never scrolled.
        let paged = inner && self.sheets > 1;
        if inner {
            let n = self.hits.len();
            self.header(c, x, s, focus);
            if paged {
                self.pager(c, sw - x, sh - foot + 7.0 * s, s);
            }
            self.drawn.extend_from_slice(&self.hits[n..]);
        }
        if self.scroll_max > 0.0 {
            // Where the page is: a thin bar down the right edge.
            let track = Rect::new(sw - 12.0 * s, body.y + 8.0 * s, 5.0 * s, body.h - 16.0 * s);
            c.rrect(track, 2.5 * s, [255, 255, 255, 18]);
            let total = body.h + self.scroll_max;
            let th = (track.h * body.h / total).max(30.0 * s);
            let ty = track.y + (track.h - th) * (self.scroll / self.scroll_max);
            c.rrect(Rect::new(track.x, ty, track.w, th), 2.5 * s, [255, 255, 255, 90]);
        }
        let hint = match self.page {
            Page::Main => "Up/Down and Enter, or click  ·  F1 or ? keys  ·  Options holds the key list",
            Page::Missions => "1-9 or Enter starts a mission  ·  Esc back",
            Page::Options => "Up/Down pick  ·  Left/Right change  ·  Backspace resets  ·  Tab next tab  ·  Esc back",
            Page::Keys if self.sheets > 1 && self.tabbed() => "Left/Right next page  ·  Tab next tab  ·  Esc or F1 back",
            Page::Keys if self.sheets > 1 => "Left/Right next page  ·  Esc or F1 back",
            Page::Keys if self.tabbed() => "Tab next tab  ·  Esc or F1 back",
            Page::Keys => "Esc or F1 back",
            Page::Bind if self.binding.is_some() => "Press the key to put it on  ·  Esc cancels",
            Page::Bind if self.sheets > 1 => "Up/Down pick  ·  Enter or click, then press the new key  ·  Left/Right next page  ·  Esc back",
            Page::Bind => "Up/Down pick  ·  Enter or click, then press the new key: the two keys swap  ·  Esc back",
            Page::Shop | Page::Stars => "",
            Page::News if self.news_tab == 0 && self.sheets > 1 => "Up/Down pick a line  ·  Left/Right or the wheel turn the page  ·  Tab things to try  ·  Esc back",
            Page::News if self.news_tab == 0 => "Up/Down pick a line  ·  Tab things to try  ·  Esc back",
            Page::News => "Up/Down pick  ·  Enter or click ticks it  ·  Tab what is new  ·  Esc back",
            Page::Runs if self.sheets > 1 => "Up/Down pick a run  ·  Left/Right or the wheel turn the page  ·  Esc back",
            Page::Runs if !self.met.is_empty() => "Up/Down pick a run  ·  Tab the slimes met  ·  Esc back",
            Page::Notes if self.sheets > 1 => "Up/Down pick one  ·  Left/Right or the wheel turn the page  ·  Esc back",
            Page::Notes if self.next_record().is_some() => "Up/Down pick one  ·  Tab the past runs  ·  Esc back",
            Page::Notes => "Up/Down pick one  ·  Esc back",
            Page::Met if !self.notes.is_empty() && self.sheets <= 1 => "Up/Down pick one  ·  Tab the field notes  ·  Esc back",
            Page::Runs => "Up/Down pick a run  ·  Esc back",
            Page::Met if self.sheets > 1 => "Up/Down pick one  ·  Left/Right or the wheel turn the page  ·  Esc back",
            Page::Met if !self.runs.is_empty() => "Up/Down pick one  ·  Tab the past runs  ·  Esc back",
            Page::Met => "Up/Down pick one  ·  Esc back",
        };
        // On the Run row: the seed typed, or how to type one.
        let on_run = self.page == Page::Main && focus == Some(Hit::Run) && !self.run_live;
        let seed_hint;
        let hint = if on_run {
            seed_hint = if self.run_seed.is_empty() {
                "Enter starts a random run  ·  type a number first to play a seed (a past run's: Past runs)".to_string()
            } else {
                format!("Seed {}: Enter starts it, with that run's planets, maps and shop  ·  Backspace takes a digit back", self.run_seed)
            };
            seed_hint.as_str()
        } else {
            hint
        };
        let mut pager_w = if paged { 170.0 * s } else { 0.0 };
        // The main page's corner: which build this is, and left of it, in
        // amber, any experiment that is on, so a game that is not the
        // default one says so before a round starts (the HUD's mark says
        // it in play). On the hint's own line: a line over it met the
        // caption box of the last rows on a narrow screen.
        if let (Page::Main, Some(b)) = (self.page, &self.build) {
            let bw = c.text(Weight::Medium, 13.5 * s, (sw - x, sh - 28.0 * s), Align::Right, &b.long, MUTED);
            pager_w = bw + 24.0 * s;
            let on: Vec<&Opt> = self.options.iter().filter(|o| o.tab == "Experiments" && !o.is_default()).collect();
            let says = match on.as_slice() {
                [] => String::new(),
                [o] => format!("Experiment on: {}", o.label),
                all => format!("{} experiments on", all.len()),
            };
            if !says.is_empty() {
                pager_w += c.text(Weight::SemiBold, 13.5 * s, (sw - x - bw - 16.0 * s, sh - 28.0 * s), Align::Right, &says, WARN) + 16.0 * s;
            }
        }
        // On the main page a notice from the game (why the map editor did
        // not start) takes the hint's place, in full view.
        let (hint, ink) = match (&self.notice, &self.note) {
            (Some(n), _) if self.page == Page::Main => (n.as_str(), WARN),
            (_, Some(n)) if matches!(self.page, Page::Bind | Page::Runs) => (n.as_str(), WARN),
            _ => (hint, MUTED),
        };
        c.text_fit(Weight::Medium, 13.5 * s, (x, sh - 28.0 * s), Align::Left, hint, sw - 2.0 * x - pager_w, ink);
    }

    fn glass(&mut self, r: Rect, c: &mut Canvas, s: f32) {
        c.shadow(r, 14.0 * s, 24.0 * s, 6.0 * s, SHADOW);
        c.panel(r, 14.0 * s, PANEL_TOP, PANEL_BOTTOM, 1.0, EDGE);
        self.hits.push((r, Hit::Panel));
    }

    /// A button row: `label` big, `sub` muted under it.
    #[allow(clippy::too_many_arguments)]
    fn item(&mut self, r: Rect, label: &str, sub: &str, hit: Hit, primary: bool, focused: bool, c: &mut Canvas, s: f32) {
        let hot = focused || self.hover.is_some_and(|p| r.contains(p));
        let (t, b) = match (primary, hot) {
            (true, false) => ([70, 156, 222, 255], [50, 124, 186, 255]),
            (true, true) => ([92, 176, 240, 255], [62, 140, 204, 255]),
            (false, false) => (BUTTON_TOP, BUTTON_BOTTOM),
            (false, true) => (BUTTON_HOVER_TOP, BUTTON_HOVER_BOTTOM),
        };
        c.panel(r, 10.0 * s, t, b, 1.0, [255, 255, 255, 34]);
        if focused {
            c.outline(r.inset(-2.0 * s), 12.0 * s, 1.5 * s, ACCENT);
        }
        let pad = 18.0 * s;
        // (17 and 12.5 until the UI review, 11-15: "the text seems too
        // small".)
        if sub.is_empty() {
            c.text(Weight::SemiBold, 18.0 * s, (r.x + pad, r.y + r.h / 2.0 + 6.5 * s), Align::Left, label, TEXT);
        } else {
            c.text(Weight::SemiBold, 18.0 * s, (r.x + pad, r.y + r.h / 2.0 - 3.0 * s), Align::Left, label, TEXT);
            let col = if primary { [220, 236, 250, 255] } else { MUTED };
            c.text_fit(Weight::Medium, 14.0 * s, (r.x + pad, r.y + r.h / 2.0 + 17.0 * s), Align::Left, sub, r.w - 2.0 * pad, col);
        }
        self.hits.push((r, hit));
    }

    /// "Give up the run" (`Hit::EndRun`) on the shop's and the star map's
    /// bottom bars, at `x`: once a first click has armed it (the store
    /// review, 2026-12-16: one click beside Land ended the run), red and
    /// saying "Yes, give up" until the next click, the bar's hint saying
    /// what that does. As wide either way, so nothing beside it moves. Its
    /// width.
    #[allow(clippy::too_many_arguments)]
    fn give_up_button(&mut self, x: f32, y: f32, h: f32, label: &str, focused: bool, c: &mut Canvas, s: f32) -> f32 {
        const ARMED: &str = "Yes, give up";
        let px = 18.0 * s;
        let asks = self.give_up_asks();
        let w = c.atlas.measure(Weight::SemiBold, px, label).max(if asks { c.atlas.measure(Weight::SemiBold, px, ARMED) } else { 0.0 }) + 36.0 * s;
        let r = Rect::new(x, y, w, h);
        if asks && self.give_up_armed {
            c.panel(r, 10.0 * s, [104, 38, 36, 255], [78, 28, 27, 255], 1.5 * s, BAD);
            if focused {
                c.outline(r.inset(-2.0 * s), 12.0 * s, 1.5 * s, ACCENT);
            }
            c.text(Weight::SemiBold, px, (r.x + 18.0 * s, r.y + h / 2.0 + 6.5 * s), Align::Left, ARMED, TEXT);
            self.hits.push((r, Hit::EndRun));
        } else {
            self.item(r, label, "", Hit::EndRun, false, focused, c, s);
        }
        w
    }

    /// The main page (the owner's pick, 11-15 19:37Z, menu A of the
    /// research's blind pair): the ways to play, then Options and the map
    /// editor, then Quit, as names alone in one column, and one caption box
    /// beside the row under the cursor (else the keyboard's) saying what it
    /// is. Until then every row carried its line under its name, 66 units
    /// a row, and at 200% the list ran under the hint and scrolled.
    fn main_page(&mut self, c: &mut Canvas, x: f32, top: f32, _w: f32, s: f32, focus: Option<Hit>) -> f32 {
        // The rules changed, by their labels; the UI size and the volume
        // are not rules ("Free play, with ui 200%", the review 11-15).
        let changed: Vec<String> = self.options.iter().filter(|o| !o.is_default() && !(matches!(o.key.as_str(), "ui" | "volume" | "music" | "shake" | "detail" | "frames") || o.key.starts_with("mix_"))).map(|o| format!("{} {}", o.label, o.value())).collect();
        let sandbox = if changed.is_empty() { "Free play on the map, with today's defaults".to_string() } else { format!("Free play, with {}", changed.join(", ")) };
        let campaign = format!("{} missions, one new verb each", self.missions.len());
        // The run first, and the one lit (the whole-game review, 11-15:
        // the run is the game; Sandbox led and was lit before). A gap
        // before Options and before Quit.
        let mut items: Vec<(&str, String, Hit, bool, bool)> = vec![
            (
                if self.run_live { "Back to the run" } else if self.run_end.is_some() { "New run" } else { "Run" },
                match (&self.run_now, &self.run_end) {
                    (Some(r), _) if self.run_live => r.line(),
                    _ if self.run_live => "The shop, then the next planet".into(),
                    _ if !self.run_seed.is_empty() => format!("A run on seed {}: the planets, maps and shop of any run on that seed", self.run_seed),
                    _ => "Planet after planet toward the slime's home world; upgrades between".into(),
                },
                Hit::Run,
                true,
                false,
            ),
            ("Endless", self.endless_saved.clone().unwrap_or_else(|| "Hold the beacon against waves of slime: build walls, turrets and pumps between them".into()), Hit::Endless, false, false),
            ("Sandbox", sandbox, Hit::Sandbox, false, false),
            ("Campaign", campaign, Hit::Campaign, false, false),
        ];
        if self.planets {
            let depth = self.option("planet").map_or("1", |o| o.value());
            items.push(("Random planet", format!("A new generated planet, planet {depth} of a run (Options: Planet)"), Hit::RandomPlanet, false, false));
        }
        items.push(("Gun range", "Every gun, card and bullet, free: build a gun and shoot the slime".into(), Hit::Range, false, false));
        items.push(("Slime viewer", "Each slime and its events on demand; tune its looks and rules, and save them".into(), Hit::Viewer, false, false));
        // The runs that ended (Direction 11-24), first of the rows that
        // are not a way to play, once there is one.
        if !self.runs.is_empty() {
            let n = self.runs.len();
            let most = self.runs.iter().map(PastRun::freed).max().unwrap_or(0);
            let won = self.runs.iter().filter(|r| r.end == "won").count();
            let met = self.met.iter().filter(|m| m.met).count();
            let met = if self.met.is_empty() { String::new() } else { format!("; {met} of {} slimes and threats met", self.met.len()) };
            let sub = format!("{n} run{} ended{}; the best time on each planet{met}", if n == 1 { "" } else { "s" }, if won > 0 { format!(", {won} won") } else { format!(", {most} planets freed at most") });
            items.push(("Past runs", sub, Hit::Runs, false, true));
        } else if !self.met.is_empty() {
            // Each slime and threat, the ones met and the ones ahead (the
            // Past runs page's second tab once a run has ended).
            let k = self.met.iter().filter(|m| m.met).count();
            let sub = format!("{k} of {} slimes and threats met: what each does, and how often you beat it", self.met.len());
            items.push(("Slimes met", sub, Hit::Met, false, true));
        }
        // What the build holds: how much is new since the last build
        // played here, and what is left to try.
        let fresh = self.build.as_ref().map_or(0, BuildPage::fresh);
        if let Some(b) = &self.build {
            let sub: Vec<String> = [b.since(), b.left()].into_iter().filter(|t| !t.is_empty()).collect();
            items.push(("What is new", sub.join(". "), Hit::Build, false, self.record_row().is_none()));
        }
        items.push(("Options", "The UI size, the game and the planet, the slime's rules, and the keys".into(), Hit::Options, false, self.build.is_none()));
        if self.edit_maps {
            items.push(("Edit maps", "Draw a map in the map editor".into(), Hit::EditMaps, false, false));
        }
        items.push(("Quit", "Close the game".into(), Hit::Quit, false, true));
        let longest = items.iter().filter(|it| it.2 != Hit::Endless).map(|it| c.atlas.measure(Weight::SemiBold, 18.0 * s, it.0)).fold(0.0f32, f32::max);
        // **Endless shares the Run row**, at its right (12-01): the page
        // was full, a twelfth row scrolled at 200% on a 1280x540 window
        // and shrank every row on 1080 lines (the fit tests), and the
        // owner wants it on the main menu ("Endless mode in the menu for
        // now", 01:03Z). The column widens to hold both names.
        let measure = |c: &Canvas, label: &str| c.atlas.measure(Weight::SemiBold, 18.0 * s, label) + 48.0 * s;
        let run_w = items.iter().find(|it| it.2 == Hit::Run).map_or(0.0, |it| measure(c, it.0));
        let side_w = items.iter().find(|it| it.2 == Hit::Endless).map_or(0.0, |it| measure(c, it.0));
        // (Room for the "What is new" row's count beside its name.)
        let w = (longest + 48.0 * s + if fresh > 0 { 70.0 * s } else { 0.0 }).max(280.0 * s).max(run_w.max(160.0 * s) + gap_x(s) + side_w);
        let side = items.iter().any(|it| it.2 == Hit::Endless);
        // Rows of 40 units, down to 34 where the page would otherwise run
        // under the hint: with the "What is new" row the page has nine,
        // and at 200% on 1080 lines nine rows of 40 scrolled (11-18). Down
        // to 30 since the slime viewer's row made ten (11-20: at 200% on a
        // 1280x540 window ten rows of 34 ran 28 units under the hint). Down
        // to 27 since Past runs' row made eleven (11-24: that window ran 22
        // units under, found when the fit test took the record pages).
        let (gap, apart_by) = (4.0 * s, 12.0 * s);
        let aparts = items.iter().filter(|it| it.4).count() as f32;
        let rows_n = items.iter().filter(|it| it.2 != Hit::Endless).count();
        // (Half a pixel under the room: filled to the last bit, the sum
        // of the rows came out 0.00003 over and the page scrolled.)
        let room = c.screen.1 as f32 - (FOOT + 12.0) * s - (top + self.scroll + 8.0 * s) - 0.5;
        let rh = ((room - aparts * apart_by) / rows_n as f32 - gap).clamp(27.0 * s, 40.0 * s);
        let mut y = top + 8.0 * s;
        let mut placed = Vec::new();
        for (label, sub, hit, primary, apart) in items {
            if apart {
                y += apart_by;
            }
            let r = match hit {
                Hit::Run if side => Rect::new(x, y, w - side_w - gap_x(s), rh),
                Hit::Endless => Rect::new(x + w - side_w, y - rh - gap, side_w, rh),
                _ => Rect::new(x, y, w, rh),
            };
            self.item(r, label, "", hit, primary, focus == Some(hit), c, s);
            if hit == Hit::Build && fresh > 0 {
                // How many lines are new to this PC, at the row's right.
                let t = format!("{fresh} new");
                let bw = c.atlas.measure(Weight::SemiBold, 13.0 * s, &t) + 18.0 * s;
                let chip = Rect::new(r.right() - 12.0 * s - bw, r.y + (rh - 22.0 * s) / 2.0, bw, 22.0 * s);
                c.rrect(chip, 11.0 * s, with_alpha(ACCENT, 0.18));
                c.text(Weight::SemiBold, 13.0 * s, (chip.x + chip.w / 2.0, chip.y + 15.5 * s), Align::Centre, &t, ACCENT);
            }
            placed.push((r, label.to_string(), sub, hit));
            if hit != Hit::Endless {
                y += rh + gap;
            }
        }
        // The row under the cursor, else the keyboard's.
        let hot = placed.iter().position(|p| self.hover.is_some_and(|h| p.0.contains(h)));
        let told = hot.or_else(|| placed.iter().position(|p| focus == Some(p.3))).map(|k| placed.swap_remove(k)).map(|(r, n, sub, _)| (r, n, sub));
        // (A notice, such as why the map editor did not start, takes the
        // hint's line: `draw`.)
        // The caption box beside the row it tells, with a notch toward it.
        // The Run row tells the run (Look D, 11-24): the one under way, or
        // the one just ended as its summary, with its planets as a strip.
        let run = told.as_ref().filter(|t| t.1 == "Back to the run" || t.1 == "New run").and_then(|_| if self.run_live { self.run_now.clone() } else { self.run_end.clone() });
        let mut strip_tip_at = None;
        if let Some((r, name, sub)) = told {
            let (name, sub) = match &run {
                Some(v) if v.over => (if v.won { "The home world is free".to_string() } else { format!("The run ended on planet {}", v.depth) }, format!("{}. New run starts again from planet 1.", v.line())),
                _ => (name, sub),
            };
            // (Past the column, so the Run row's caption clears Endless.)
            let bx = r.right().max(x + w) + 18.0 * s;
            let bw = (if run.is_some() { 460.0 } else { 380.0 } * s).min(c.screen.0 as f32 - x - bx);
            let tw = bw - 32.0 * s;
            let lines = Self::count(c, Weight::Medium, 15.0 * s, tw, &sub);
            let strip_h = if run.is_some() { 44.0 * s } else { 0.0 };
            // An ended run's summary lists its planets under the strip.
            let rows_h = run.as_ref().filter(|v| v.over).map_or(0.0, |v| v.stops.len().div_ceil(if v.stops.len() > 6 { 2 } else { 1 }) as f32 * 21.0 * s + 10.0 * s);
            let bh = 48.0 * s + lines * 22.0 * s + strip_h + rows_h;
            let by = r.y.min(c.screen.1 as f32 - FOOT * s - 12.0 * s - bh);
            let b = Rect::new(bx, by, bw, bh);
            c.shadow(b, 10.0 * s, 18.0 * s, 4.0 * s, SHADOW);
            c.panel(b, 10.0 * s, PANEL_TOP, PANEL_BOTTOM, 1.0, EDGE);
            let mid = r.y + r.h / 2.0;
            for k in 0..6 {
                let d = 6.0 - k as f32;
                c.rrect(Rect::new(bx - d * s, mid - d * s, (d + 1.0) * s, 2.0 * d * s), 0.0, PANEL_TOP);
            }
            c.text(Weight::SemiBold, 18.0 * s, (bx + 16.0 * s, by + 30.0 * s), Align::Left, &name, TEXT);
            self.lines(c, Weight::Medium, 15.0 * s, (bx + 16.0 * s, by + 54.0 * s), tw, 22.0 * s, &sub, [201, 210, 219, 255]);
            if let Some(v) = &run {
                let sr = Rect::new(bx + 16.0 * s, b.bottom() - 14.0 * s - 30.0 * s - rows_h, tw, 30.0 * s);
                strip_tip_at = run_strip(c, &v.stops, sr, self.hover, s);
                if v.over {
                    run_rows(c, &v.stops, Rect::new(bx + 16.0 * s, sr.bottom() + 12.0 * s, tw, rows_h), s);
                }
            }
        }
        if let Some((at, t)) = strip_tip_at {
            strip_tip(c, at, &t, s);
        }
        y
    }

    /// The inner pages' header: the page's name, the Options tabs (the key
    /// list is the last), and Back at the right.
    fn header(&mut self, c: &mut Canvas, x: f32, s: f32, focus: Option<Hit>) {
        let sw = c.screen.0 as f32;
        let h = HEAD * s;
        c.rrect(Rect::new(0.0, 0.0, sw, h), 0.0, [8, 11, 14, 236]);
        c.rrect(Rect::new(0.0, h - s.max(1.0), sw, s.max(1.0)), 0.0, EDGE);
        // (The build page is named for the build: "Build 3127".)
        let build = self.build.as_ref().filter(|_| self.page == Page::News);
        let name = match self.page {
            Page::Missions => "Campaign".to_string(),
            Page::Runs | Page::Met | Page::Notes if self.record_tabs().len() > 1 => "Record".to_string(),
            Page::Runs => "Past runs".to_string(),
            Page::Met => "Slimes met".to_string(),
            Page::Notes => "Field notes".to_string(),
            Page::News => build.map_or(String::new(), |b| {
                let mut n = b.name.clone();
                if let Some(f) = n.get_mut(0..1) {
                    f.make_ascii_uppercase();
                }
                n
            }),
            Page::Bind => "Change keys".into(),
            _ if self.tabbed() => "Options".into(),
            _ => "Keys".into(),
        };
        // Its tabs count what is left to look at: the lines new to this
        // PC, the things not ticked.
        let counted = |t: &str, n: usize| if n > 0 { format!("{t} ({n})") } else { t.to_string() };
        let tabs: Vec<(String, Hit)> = match build {
            Some(b) => vec![(counted("What is new", b.fresh()), Hit::NewsTab(0)), (counted("Things to try", b.untried()), Hit::NewsTab(1))],
            None if self.tabbed() => self.tabs().into_iter().enumerate().map(|(k, t)| (t, Hit::Tab(k))).collect(),
            // The runs that ended and the slimes met, two tabs of one place.
            None if matches!(self.page, Page::Runs | Page::Met | Page::Notes) && self.record_tabs().len() > 1 => self
                .record_tabs()
                .into_iter()
                .map(|(p, hit)| {
                    let of = |v: &[Met]| format!("{} of {}", v.iter().filter(|m| m.met).count(), v.len());
                    let t = match p {
                        Page::Met => format!("Slimes met ({})", of(&self.met)),
                        Page::Notes => format!("Field notes ({})", of(&self.notes)),
                        _ => "Past runs".to_string(),
                    };
                    (t, hit)
                })
                .collect(),
            None => Vec::new(),
        };
        let tx = x + c.text(Weight::SemiBold, 22.0 * s, (x, 36.0 * s), Align::Left, &name, TEXT) + 24.0 * s;
        let back = Rect::new(sw - x - 116.0 * s, 10.0 * s, 116.0 * s, 36.0 * s);
        // The key list's way to its Change keys page, and that page's
        // reset, left of Back.
        let extra = match self.page {
            Page::Keys if !self.binds.is_empty() => Some(("Change keys", Hit::Rebind)),
            Page::Bind => Some(("Reset keys", Hit::ResetKeys)),
            Page::Runs if !self.runs.is_empty() => Some(("Play this run again", Hit::Replay)),
            _ => None,
        };
        let back_x = match extra {
            Some((label, hit)) => {
                let w = c.atlas.measure(Weight::SemiBold, 16.0 * s, label) + 28.0 * s;
                let r = Rect::new(back.x - 10.0 * s - w, back.y, w, back.h);
                self.small_button(r, label, "", hit, focus == Some(hit), c, s);
                r.x
            }
            None => back.x,
        };
        if !tabs.is_empty() {
            let lit = match self.page {
                Page::News => self.news_tab,
                Page::Keys => tabs.len() - 1,
                Page::Runs | Page::Met | Page::Notes => self.record_tabs().iter().position(|t| t.0 == self.page).unwrap_or(0),
                _ => self.opt_tab,
            };
            let mut tx = tx;
            for (k, (t, hit)) in tabs.iter().enumerate() {
                let w = c.atlas.measure(Weight::SemiBold, 15.0 * s, t) + 28.0 * s;
                let r = Rect::new(tx, 11.0 * s, w, 34.0 * s);
                if r.right() > back_x - 12.0 * s {
                    break;
                }
                let on = k == lit;
                let hot = self.hover.is_some_and(|p| r.contains(p));
                let (top, bottom) = match (on, hot) {
                    (true, _) => ([40, 70, 98, 255], [30, 54, 78, 255]),
                    (false, true) => (BUTTON_HOVER_TOP, BUTTON_HOVER_BOTTOM),
                    (false, false) => (BUTTON_TOP, BUTTON_BOTTOM),
                };
                c.panel(r, 8.0 * s, top, bottom, 1.0, if on { ACCENT } else { [255, 255, 255, 30] });
                c.text(Weight::SemiBold, 15.0 * s, (r.x + 14.0 * s, r.y + 22.5 * s), Align::Left, t, if on { TEXT } else { MUTED });
                self.hits.push((r, *hit));
                tx = r.right() + 8.0 * s;
            }
        }
        self.small_button(back, "Back", "Esc", Hit::Back, focus == Some(Hit::Back), c, s);
    }

    /// A one-line button with its key small at the right.
    #[allow(clippy::too_many_arguments)]
    fn small_button(&mut self, r: Rect, label: &str, key: &str, hit: Hit, focused: bool, c: &mut Canvas, s: f32) {
        let hot = focused || self.hover.is_some_and(|p| r.contains(p));
        let (t, b) = if hot { (BUTTON_HOVER_TOP, BUTTON_HOVER_BOTTOM) } else { (BUTTON_TOP, BUTTON_BOTTOM) };
        c.panel(r, 8.0 * s, t, b, 1.0, [255, 255, 255, 34]);
        if focused {
            c.outline(r.inset(-2.0 * s), 10.0 * s, 1.5 * s, ACCENT);
        }
        c.text(Weight::SemiBold, 16.0 * s, (r.x + 14.0 * s, r.y + r.h / 2.0 + 6.0 * s), Align::Left, label, TEXT);
        if !key.is_empty() {
            c.text(Weight::Medium, 12.5 * s, (r.right() - 10.0 * s, r.y + r.h / 2.0 + 5.0 * s), Align::Right, key, MUTED);
        }
        self.hits.push((r, hit));
    }

    /// "<  2 of 3  >" ending at `right`, from `y` down, for a paged list
    /// (in the foot, right of the hint).
    fn pager(&mut self, c: &mut Canvas, right: f32, y: f32, s: f32) {
        if self.sheets <= 1 {
            return;
        }
        let bw = 34.0 * s;
        let next = Rect::new(right - bw, y, bw, 30.0 * s);
        let label = format!("{} of {}", self.sheet + 1, self.sheets);
        let lw = c.atlas.measure(Weight::SemiBold, 14.5 * s, &label) + 20.0 * s;
        let prev = Rect::new(next.x - lw - bw, y, bw, 30.0 * s);
        c.text(Weight::SemiBold, 14.5 * s, (prev.right() + lw / 2.0, y + 20.0 * s), Align::Centre, &label, TEXT);
        for (r, by, t) in [(prev, -1isize, "<"), (next, 1, ">")] {
            let hot = self.hover.is_some_and(|p| r.contains(p));
            c.panel(r, 7.0 * s, if hot { BUTTON_HOVER_TOP } else { BUTTON_TOP }, if hot { BUTTON_HOVER_BOTTOM } else { BUTTON_BOTTOM }, 1.0, [255, 255, 255, 30]);
            c.text(Weight::SemiBold, 15.0 * s, (r.x + r.w / 2.0, r.y + 20.0 * s), Align::Centre, t, TEXT);
            self.hits.push((r, Hit::Flip(by)));
        }
    }

    /// The list and the note beside it: the list's width and the note's,
    /// on an inner page `x` from each side.
    fn split(&self, c: &Canvas, x: f32, s: f32) -> (f32, f32) {
        let avail = c.screen.0 as f32 - 2.0 * x;
        // (To 600 from 480, and the list to 760 from 680, Look D 11-24: at
        // 4K the pages stopped 690 pixels short of the right edge.)
        let note = (avail * 0.42).clamp(300.0 * s, 600.0 * s).min(avail * 0.5);
        let list = (avail - note - 20.0 * s).min(760.0 * s);
        (list, note)
    }

    /// The room an inner page's body has under its header, over its hint.
    fn room(&self, c: &Canvas, top: f32, s: f32) -> f32 {
        // (The 12 units the page keeps over its hint: `draw`'s scroll_max.)
        c.screen.1 as f32 - FOOT * s - 12.0 * s - top
    }

    /// The missions as one-line rows, a page of them if they do not fit,
    /// with the one under the cursor (else the keyboard's) told in full in
    /// a note beside them. (Two-line rows of 78 units until 11-15: eight
    /// needed 624 units, more than a 1080-line screen has at 200%.)
    fn missions_page(&mut self, c: &mut Canvas, x: f32, top: f32, _w: f32, s: f32, focus: Option<Hit>) -> f32 {
        let n = self.missions.len();
        let (lw, nw) = self.split(c, x, s);
        let rh = 46.0 * s;
        let room = self.room(c, top, s);
        let per = ((room - 16.0 * s) / rh).floor().max(1.0) as usize;
        if let Some(k) = focus.and_then(|h| if let Hit::Mission(i) = h { Some(i) } else { None }) {
            self.sheet = k / per;
        }
        let (shown, pages) = sheet_of(n, per, self.sheet);
        (self.sheets, self.per) = (pages, per);
        self.sheet = self.sheet.min(pages - 1);
        let panel = Rect::new(x, top, lw, shown.len().max(1) as f32 * rh + 16.0 * s);
        self.glass(panel, c, s);
        if n == 0 {
            c.text(Weight::Medium, 16.0 * s, (x + 20.0 * s, top + 34.0 * s), Align::Left, "No missions found", MUTED);
        }
        let mut told = None;
        let mut y = panel.y + 8.0 * s;
        for i in shown {
            let e = self.missions[i].clone();
            let row = Rect::new(panel.x + 8.0 * s, y, panel.w - 16.0 * s, rh - 4.0 * s);
            let focused = focus == Some(Hit::Mission(i));
            let hot = self.hover.is_some_and(|p| row.contains(p));
            if focused || hot {
                c.rrect(row, 9.0 * s, [255, 255, 255, if focused { 22 } else { 12 }]);
            }
            if focused {
                c.outline(row, 9.0 * s, 1.5 * s, ACCENT);
            }
            if hot || (focused && told.is_none()) {
                told = Some(i);
            }
            let base = row.y + row.h / 2.0 + 6.0 * s;
            let dw = c.atlas.measure(Weight::Medium, 14.0 * s, &e.detail).min(row.w * 0.4);
            c.text_fit(Weight::SemiBold, 17.0 * s, (row.x + 14.0 * s, base), Align::Left, &format!("{}. {}", i + 1, e.name), row.w - dw - 44.0 * s, TEXT);
            c.text_fit(Weight::Medium, 14.0 * s, (row.right() - 14.0 * s, base), Align::Right, &e.detail, row.w * 0.4, MUTED);
            self.hits.push((row, Hit::Mission(i)));
            y += rh;
        }
        // The note: the mission under the cursor, else the keyboard's, else
        // the first.
        if let Some(e) = told.or((n > 0).then_some(0)).map(|i| (i, self.missions[i].clone())) {
            let (i, e) = e;
            let tw = nw - 36.0 * s;
            let lines = Self::count(c, Weight::SemiBold, 21.0 * s, tw, &format!("{}. {}", i + 1, e.name)) * 28.0 + Self::count(c, Weight::Medium, 15.5 * s, tw, &e.says) * 23.0 + Self::count(c, Weight::Medium, 14.0 * s, tw, &e.detail) * 21.0;
            let need = (36.0 + 10.0 + 48.0) * s + lines * s;
            let tall = if e.glance.is_some() { need + 320.0 * s } else { 0.0 };
            let r = Rect::new(x + lw + 20.0 * s, top, nw, panel.h.max(220.0 * s).max(need).max(tall).min(room));
            self.glass(r, c, s);
            let px = r.x + 18.0 * s;
            let mut y = r.y + 36.0 * s;
            y += self.lines(c, Weight::SemiBold, 21.0 * s, (px, y), tw, 28.0 * s, &format!("{}. {}", i + 1, e.name), TEXT) + 6.0 * s;
            y += self.lines(c, Weight::Medium, 15.5 * s, (px, y), tw, 23.0 * s, &e.says, TEXT) + 4.0 * s;
            y += self.lines(c, Weight::Medium, 14.0 * s, (px, y), tw, 21.0 * s, &e.detail, MUTED);
            // Its map, as the shop shows the planet ahead, in what the
            // note has left above its foot line.
            if let Some(g) = &e.glance {
                let (gw, gh) = (tw, r.bottom() - 66.0 * s - y);
                let ar = g.w as f32 / g.h.max(1) as f32;
                let (w, h) = if gw / ar <= gh { (gw, gw / ar) } else { (gh * ar, gh) };
                if h >= 60.0 * s {
                    shop::draw_glance(c, g, Rect::new(px, y - 4.0 * s, w, h), s);
                }
            }
            c.text(Weight::Medium, 13.5 * s, (px, r.bottom() - 18.0 * s), Align::Left, &format!("Click or {} starts it", i + 1), MUTED);
        }
        panel.bottom()
    }

    /// The lines `text` wraps to in `max` (none when empty).
    fn count(c: &Canvas, weight: Weight, px: f32, max: f32, text: &str) -> f32 {
        if text.is_empty() {
            0.0
        } else {
            c.wrap(weight, px, max, text).len() as f32
        }
    }

    /// Wrapped text from a first baseline at `at`; the height it took
    /// (to the next first baseline).
    #[allow(clippy::too_many_arguments)]
    fn lines(&self, c: &mut Canvas, weight: Weight, px: f32, at: (f32, f32), max: f32, lead: f32, text: &str, colour: Rgba) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        c.paragraph(weight, px, at, max, lead, text, colour) as f32 * lead
    }

    /// The Options page: the tab's settings as one-line rows (a page of
    /// them if a tab outgrows the screen), and beside them the focused
    /// one's whole note, its default and its reset. Until 11-15 every
    /// setting was a two-line row of 62 units with its note cut to fit,
    /// 17 of them, so the page scrolled even at 100% on 1080 lines; three
    /// researchers on the owner's "Having to scroll is horrible" (17:31Z)
    /// agreed on tabs, single-line rows and a fixed note pane
    /// (`Reports/menu-layout-research-2026-11-15/`).
    fn options_page(&mut self, c: &mut Canvas, x: f32, top: f32, _w: f32, s: f32, focus: Option<Hit>) -> f32 {
        let opts = self.tab_opts();
        if !opts.is_empty() && opts.iter().all(|&i| self.options[i].exp.is_some()) {
            return self.experiments_page(c, x, top, s, focus, &opts);
        }
        let n = opts.len();
        let (lw, nw) = self.split(c, x, s);
        let rh = 46.0 * s;
        let room = self.room(c, top, s);
        let per = ((room - 16.0 * s) / rh).floor().max(1.0) as usize;
        // The page follows the keyboard's row.
        if let Some(k) = focus.and_then(|h| if let Hit::Reset(i) = h { opts.iter().position(|&o| o == i) } else { None }) {
            self.sheet = k / per;
        }
        let (shown, pages) = sheet_of(n, per, self.sheet);
        (self.sheets, self.per) = (pages, per);
        self.sheet = self.sheet.min(pages - 1);
        let panel = Rect::new(x, top, lw, shown.len().max(1) as f32 * rh + 16.0 * s);
        self.glass(panel, c, s);
        let mut told = None;
        let mut y = panel.y + 8.0 * s;
        for &i in &opts[shown] {
            let o = self.options[i].clone();
            let row = Rect::new(panel.x + 8.0 * s, y, panel.w - 16.0 * s, rh - 4.0 * s);
            let focused = focus == Some(Hit::Reset(i));
            let hot = self.hover.is_some_and(|p| row.contains(p));
            if focused || hot {
                c.rrect(row, 9.0 * s, [255, 255, 255, if focused { 22 } else { 12 }]);
            }
            if focused {
                c.outline(row, 9.0 * s, 1.5 * s, ACCENT);
            }
            if hot || (focused && told.is_none()) {
                told = Some(i);
            }
            self.hits.push((row, Hit::Reset(i)));
            // The value between its arrows.
            let aw = 30.0 * s;
            let vw = 130.0 * s;
            let next = Rect::new(row.right() - 8.0 * s - aw, row.y + (row.h - 30.0 * s) / 2.0, aw, 30.0 * s);
            let prev = Rect::new(next.x - vw - aw, next.y, aw, 30.0 * s);
            let base = row.y + row.h / 2.0 + 6.0 * s;
            let lx = row.x + 14.0 * s;
            let label_w = c.text_fit(Weight::SemiBold, 17.0 * s, (lx, base), Align::Left, &o.label, prev.x - lx - 30.0 * s, TEXT);
            if !o.is_default() {
                // Moved off its default: a dot after the name (the note
                // says what it was).
                c.rrect(Rect::new(lx + label_w + 8.0 * s, base - 9.0 * s, 7.0 * s, 7.0 * s), 3.5 * s, WARN);
            }
            for (r, by, label) in [(prev, -1isize, "<"), (next, 1, ">")] {
                let hot = self.hover.is_some_and(|p| r.contains(p));
                c.panel(r, 7.0 * s, if hot { BUTTON_HOVER_TOP } else { BUTTON_TOP }, if hot { BUTTON_HOVER_BOTTOM } else { BUTTON_BOTTOM }, 1.0, [255, 255, 255, 30]);
                c.text(Weight::SemiBold, 15.0 * s, (r.x + r.w / 2.0, r.y + 20.0 * s), Align::Centre, label, TEXT);
                self.hits.push((r, Hit::Turn(i, by)));
            }
            let vc = if o.is_default() { TEXT } else { WARN };
            c.text_fit(Weight::SemiBold, 16.0 * s, (prev.right() + vw / 2.0, base), Align::Centre, o.value(), vw - 8.0 * s, vc);
            y += rh;
        }
        // The note: the row under the cursor, else the keyboard's, else
        // the tab's first.
        let tw = nw - 36.0 * s;
        let told = told.or(opts.first().copied()).map(|i| (i, self.options[i].clone()));
        let state = |o: &Opt| {
            if o.is_default() {
                format!("{} is the default", o.value())
            } else {
                format!("Now {}  ·  the default is {}", o.value(), o.choices[o.default])
            }
        };
        // Every rule back (the UI size kept), and where the defaults come
        // from (D5: "applies to this build"), at the note's foot.
        let foot = "Defaults are this build's; they move as the game is tuned";
        let fl = Self::count(c, Weight::Medium, 13.0 * s, tw, foot);
        let tail = 8.0 * s + fl * 19.0 * s + 66.0 * s;
        // As tall as the list, or as the note needs.
        let need = told.as_ref().map_or(0.0, |(_, o)| {
            let lines = Self::count(c, Weight::SemiBold, 21.0 * s, tw, &o.label) * 28.0 + Self::count(c, Weight::Medium, 15.5 * s, tw, &o.note) * 23.0 + Self::count(c, Weight::Medium, 14.0 * s, tw, &state(o)) * 21.0;
            (48.0 + if o.is_default() { -10.0 } else { 30.0 }) * s + lines * s
        });
        let r = Rect::new(x + lw + 20.0 * s, top, nw, panel.h.max(300.0 * s).max(need + tail).min(room));
        self.glass(r, c, s);
        let px = r.x + 18.0 * s;
        let all = Rect::new(px, r.bottom() - 54.0 * s, (190.0 * s).min(tw), 40.0 * s);
        if let Some((i, o)) = told {
            let mut y = r.y + 36.0 * s;
            y += self.lines(c, Weight::SemiBold, 21.0 * s, (px, y), tw, 28.0 * s, &o.label, TEXT) + 6.0 * s;
            y += self.lines(c, Weight::Medium, 15.5 * s, (px, y), tw, 23.0 * s, &o.note, TEXT) + 6.0 * s;
            y += self.lines(c, Weight::Medium, 14.0 * s, (px, y), tw, 21.0 * s, &state(&o), MUTED);
            if !o.is_default() {
                let label = format!("Back to {}", o.choices[o.default]);
                let bw = (c.atlas.measure(Weight::SemiBold, 16.0 * s, &label) + 70.0 * s).min(tw);
                let b = Rect::new(px, y - 6.0 * s, bw, 36.0 * s);
                if b.bottom() <= all.y - 8.0 * s - fl * 19.0 * s {
                    self.small_button(b, &label, "Bksp", Hit::Default(i), false, c, s);
                }
            }
        }
        c.paragraph(Weight::Medium, 13.0 * s, (px, all.y - 12.0 * s - (fl - 1.0) * 19.0 * s), tw, 19.0 * s, foot, MUTED);
        self.small_button(all, "All to defaults", "", Hit::ResetAll, focus == Some(Hit::ResetAll), c, s);
        panel.bottom().max(r.bottom())
    }

    /// **The Experiments tab** (the Look and interface lane, 2026-11-19):
    /// the declared switches as cards (`ui::experiment_card`), each with
    /// its state, its choices as one button, its lane, the day it landed,
    /// when a pick applies in play, what you will see and why it is off,
    /// all whole; over them what an experiment is and the count against
    /// the plan's limit of three. The keyboard walks the cards as rows
    /// (Up/Down, Left/Right turns one, Backspace sets it back). Until
    /// 11-19 the tab was the other tabs' one-line rows with every reason
    /// run into the note pane, and no lane, date or count anywhere. A
    /// list that outgrows the screen is paged, never scrolled.
    fn experiments_page(&mut self, c: &mut Canvas, x: f32, top: f32, s: f32, focus: Option<Hit>, opts: &[usize]) -> f32 {
        let sw = c.screen.0 as f32;
        let room = self.room(c, top, s);
        let cards: Vec<(usize, Experiment)> = opts.iter().map(|&i| (i, self.options[i].as_experiment())).collect();
        let words = format!("{} of {} allowed  ·  {} on in this game", cards.len(), self.most_off, cards.iter().filter(|(_, e)| e.at != e.default).count());
        let say = "At most three at once across the game. Each is settled once you have played it: on for everyone, one slime's trait, or deleted. A pick here lasts until the game closes";
        // The head: what an experiment is, the count against the limit,
        // and every switch back to the default game; then as many cards a
        // page as fit every page, at least `EXP_PER_PAGE` (the owner,
        // 12-06: "you can fit 5 experiment cards per page"; till then the
        // tallest card set the count, three or four with the rock rows),
        // the page a step smaller if need be, down to `EXP_SHRINK` of the
        // UI size. (A foot under the cards for the reset left room for one
        // card a page at 200% on 1080 lines.)
        let s0 = s;
        let mut s = s;
        let (w, pad, inner, gap, heights, mw, head, per) = loop {
            let w = (sw - 2.0 * x).min(1000.0 * s);
            let pad = 16.0 * s;
            let inner = w - 2.0 * pad;
            let heights: Vec<f32> = cards.iter().map(|(_, e)| experiment_card_h(c, inner, e, false, s)).collect();
            let gap = 10.0 * s;
            let mw = 26.0 * self.most_off.max(cards.len()) as f32 * s + 8.0 * s + c.atlas.measure(Weight::SemiBold, 14.0 * s, &words);
            let sub = Self::count(c, Weight::Medium, 14.0 * s, w - 2.0 * pad - 8.0 * s, say);
            let head = 50.0 * s + sub * 20.0 * s + 8.0 * s;
            // The most a page that fits every chunk of that many.
            let body = room - head - 2.0 * pad + gap;
            let per = (1..=heights.len().max(1)).rev().find(|&k| heights.chunks(k).all(|p| p.iter().map(|h| h + gap).sum::<f32>() <= body)).unwrap_or(1);
            if per >= EXP_PER_PAGE.min(heights.len()) || s * 0.92 < s0 * EXP_SHRINK {
                break (w, pad, inner, gap, heights, mw, head, per);
            }
            s *= 0.92;
        };
        if let Some(k) = focus.and_then(|h| if let Hit::Reset(i) = h { opts.iter().position(|&o| o == i) } else { None }) {
            self.sheet = k / per;
        }
        let (shown, pages) = sheet_of(cards.len(), per, self.sheet);
        (self.sheets, self.per) = (pages, per);
        self.sheet = self.sheet.min(pages - 1);
        let body: f32 = heights[shown.clone()].iter().map(|h| h + gap).sum::<f32>() - gap;
        let panel = Rect::new(x, top, w, (head + body + 2.0 * pad).min(room.max(head)));
        self.glass(panel, c, s);
        let px = panel.x + pad + 4.0 * s;
        let all = Rect::new(panel.right() - pad - 170.0 * s, panel.y + 14.0 * s, 170.0 * s, 34.0 * s);
        self.small_button(all, "All to defaults", "", Hit::ResetAll, focus == Some(Hit::ResetAll), c, s);
        let on = cards.iter().filter(|(_, e)| e.at != e.default).count();
        let tw = c.text_fit(Weight::SemiBold, 19.0 * s, (px, panel.y + 38.0 * s), Align::Left, "Built, but not the default game yet", all.x - px - mw - 40.0 * s, TEXT);
        experiment_meter(c, ((all.x - 24.0 * s - mw).max(px + tw + 24.0 * s), panel.y + 37.0 * s), cards.len(), on, self.most_off, s);
        self.lines(c, Weight::Medium, 14.0 * s, (px, panel.y + 64.0 * s), w - 2.0 * pad - 8.0 * s, 20.0 * s, say, MUTED);
        let mut y = panel.y + pad + head;
        for (j, (i, e)) in cards[shown.clone()].iter().enumerate() {
            let h = heights[shown.start + j];
            let card = Rect::new(panel.x + pad, y, inner, h);
            let focused = focus == Some(Hit::Reset(*i));
            // The card takes the focus on a click; its buttons pick (they
            // are drawn after it, so they are on top).
            self.hits.push((card, Hit::Reset(*i)));
            for (b, k) in experiment_card(c, card, e, self.hover, focused, false, s) {
                self.hits.push((b, Hit::Pick(*i, k)));
            }
            y += h + gap;
        }
        panel.bottom()
    }

    /// **What is new** (the build page's first tab): the list's lines as
    /// one-line rows, the ones new to this PC first and marked, each run
    /// of one day under that day's heading ("Tuesday 24 November · 11
    /// new", then the days already played on; Direction 11-24: the list
    /// was 300 lines), a page of them if they outgrow the screen. Beside
    /// them, the things to try as one-line rows with their ticks (they sat
    /// a tab away), and under those the line under the cursor (else the
    /// keyboard's, else the first) in full: what the
    /// player will see, how to try it, who wrote it and when. The same
    /// list-and-note shape as Options and the campaign, since a line is
    /// two or three sentences and a row has room for half of one.
    fn news_page(&mut self, c: &mut Canvas, x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let Some(b) = self.build.clone() else { return top };
        let n = b.news.len();
        let (lw, nw) = self.split(c, x, s);
        let room = self.room(c, top, s);
        // The things to try, a row each, over the note: a click ticks one
        // (as on their own tab, which tells them in full), and the note
        // tells the one under the cursor. (Over the list until the 4K
        // film: at 250% on 2160 lines it left three lines a page.)
        let mut hot_try = None;
        let nx = x + lw + 20.0 * s;
        let mut nt = top;
        if !b.to_try.is_empty() {
            let (th, tcap) = (30.0 * s, 38.0 * s);
            let tp = Rect::new(nx, top, nw, tcap + b.to_try.len() as f32 * th + 8.0 * s);
            self.glass(tp, c, s);
            let left = b.untried();
            let head = if left == 0 { format!("Things to try: all {} ticked", b.to_try.len()) } else { format!("Things to try: {left} of {} not ticked yet", b.to_try.len()) };
            c.text_fit(Weight::SemiBold, 15.0 * s, (tp.x + 20.0 * s, tp.y + 27.0 * s), Align::Left, &head, tp.w - 40.0 * s, if left > 0 { ACCENT } else { MUTED });
            let mut y = tp.y + tcap;
            for (i, t) in b.to_try.iter().enumerate() {
                let row = Rect::new(tp.x + 8.0 * s, y, tp.w - 16.0 * s, th - 2.0 * s);
                let hot = self.hover.is_some_and(|p| row.contains(p));
                if hot {
                    c.rrect(row, 8.0 * s, [255, 255, 255, 12]);
                    hot_try = Some(i);
                }
                let tick = Rect::new(row.x + 12.0 * s, row.y + (row.h - 18.0 * s) / 2.0, 18.0 * s, 18.0 * s);
                if t.tried {
                    c.rrect(tick, 5.0 * s, with_alpha(GOOD, 0.22));
                    c.outline(tick, 5.0 * s, 1.5 * s, GOOD);
                    c.icon(Icon::Check, (tick.x + 2.0 * s, tick.y + 2.0 * s), 14.0 * s, GOOD);
                } else {
                    c.outline(tick, 5.0 * s, 1.5 * s, if hot { TEXT } else { MUTED });
                }
                let tx = tick.right() + 12.0 * s;
                c.text_fit(Weight::Medium, 14.5 * s, (tx, row.y + row.h / 2.0 + 5.0 * s), Align::Left, &t.text, row.right() - 10.0 * s - tx, if t.tried { MUTED } else { TEXT });
                self.hits.push((row, Hit::Try(i)));
                y += th;
            }
            nt = tp.bottom() + 14.0 * s;
        }
        let lt = top;
        // The rows: each day's heading, then its lines. The list comes
        // new first, then by day, so a day may head both parts.
        let rows = news_rows(&b.news);
        let (rh, dh, cap) = (40.0 * s, 30.0 * s, 40.0 * s);
        let h_of = |r: &NewsRow| if matches!(r, NewsRow::Day(..)) { dh } else { rh };
        // Pages by height; a heading never ends a page, and a page that
        // starts inside a day says its heading again.
        let col = (room - (lt - top) - cap - 12.0 * s).max(2.0 * dh + rh);
        let mut first = vec![0usize];
        let mut used = 0.0f32;
        for (k, r) in rows.iter().enumerate() {
            if used + h_of(r) > col && used > 0.0 {
                let at = if k > 0 && matches!(rows[k - 1], NewsRow::Day(..)) && first.last() != Some(&(k - 1)) { k - 1 } else { k };
                first.push(at);
                used = rows[at..k].iter().map(h_of).sum::<f32>() + if matches!(rows[at], NewsRow::Line(_)) { dh } else { 0.0 };
            }
            used += h_of(r);
        }
        if let Some(Hit::Line(i)) = focus {
            let at = rows.iter().position(|r| *r == NewsRow::Line(i)).unwrap_or(0);
            self.sheet = first.iter().rposition(|&f| f <= at).unwrap_or(0);
        }
        self.sheets = first.len();
        self.sheet = self.sheet.min(self.sheets - 1);
        let (from, to) = (first[self.sheet], first.get(self.sheet + 1).copied().unwrap_or(rows.len()));
        // Where a page turn puts the keyboard: each page's first line.
        self.try_first = first.iter().map(|&f| rows[f..].iter().find_map(|r| if let NewsRow::Line(i) = r { Some(*i) } else { None }).unwrap_or(0)).collect();
        // The heading a page inside a day says again.
        let again = matches!(rows.get(from), Some(NewsRow::Line(_))).then(|| rows[..from].iter().rev().find(|r| matches!(r, NewsRow::Day(..))).cloned()).flatten();
        let used: f32 = again.iter().chain(&rows[from..to]).map(h_of).sum();
        let panel = Rect::new(x, lt, lw, cap + used.max(rh) + 12.0 * s);
        self.glass(panel, c, s);
        // How much is new, and since which build.
        c.text_fit(Weight::SemiBold, 15.0 * s, (panel.x + 20.0 * s, panel.y + 28.0 * s), Align::Left, &b.since(), panel.w - 40.0 * s, if b.fresh() > 0 { ACCENT } else { MUTED });
        let chip_w = c.atlas.measure(Weight::SemiBold, 12.5 * s, "NEW") + 14.0 * s;
        let first_line = rows[from..to].iter().find_map(|r| if let NewsRow::Line(i) = r { Some(*i) } else { None });
        let mut told = None;
        let mut y = panel.y + cap + 4.0 * s;
        for r in again.iter().chain(&rows[from..to]) {
            let i = match r {
                NewsRow::Day(t, new) => {
                    // (A hairline over each heading but the page's first.)
                    if y > panel.y + cap + 5.0 * s {
                        c.rrect(Rect::new(panel.x + 18.0 * s, y + 2.0 * s, panel.w - 36.0 * s, 1.0 * s), 0.0, [255, 255, 255, 18]);
                    }
                    c.text_fit(Weight::SemiBold, 13.5 * s, (panel.x + 20.0 * s, y + dh - 8.0 * s), Align::Left, t, panel.w - 40.0 * s, if *new { ACCENT } else { MUTED });
                    y += dh;
                    continue;
                }
                NewsRow::Line(i) => *i,
            };
            let l = &b.news[i];
            let row = Rect::new(panel.x + 8.0 * s, y, panel.w - 16.0 * s, rh - 4.0 * s);
            let focused = focus == Some(Hit::Line(i));
            let hot = self.hover.is_some_and(|p| row.contains(p));
            if focused || hot {
                c.rrect(row, 9.0 * s, [255, 255, 255, if focused { 22 } else { 12 }]);
            }
            if focused {
                c.outline(row, 9.0 * s, 1.5 * s, ACCENT);
            }
            if hot || (focused && told.is_none()) {
                told = Some(i);
            }
            let base = row.y + row.h / 2.0 + 5.5 * s;
            let mut tx = row.x + 10.0 * s;
            if l.new {
                let chip = Rect::new(tx, row.y + (row.h - 20.0 * s) / 2.0, chip_w, 20.0 * s);
                c.rrect(chip, 10.0 * s, with_alpha(ACCENT, 0.18));
                c.text(Weight::SemiBold, 12.5 * s, (chip.x + chip.w / 2.0, chip.y + 14.5 * s), Align::Centre, "NEW", ACCENT);
            }
            // (The seen lines keep the chip's column, so the words line
            // up. The day is the heading's since 11-24, not a column.)
            tx += chip_w + 10.0 * s;
            let (weight, ink) = if l.new { (Weight::SemiBold, TEXT) } else { (Weight::Medium, [201, 210, 219, 255]) };
            c.text_fit(weight, 15.5 * s, (tx, base), Align::Left, &l.sees, row.right() - 12.0 * s - tx, ink);
            self.hits.push((row, Hit::Line(i)));
            y += rh;
        }
        if n == 0 {
            c.text(Weight::Medium, 15.5 * s, (panel.x + 20.0 * s, panel.y + cap + 28.0 * s), Align::Left, "The list is empty", MUTED);
        }
        let bottom = panel.bottom();
        // The note: the thing to try under the cursor, else the line. Its
        // text shrinks a step or two before it is cut: the longest lines
        // at 200% on 1080 lines need it.
        let tw = nw - 36.0 * s;
        // (Half a pixel under: filled to the last bit, the sum came out
        // 0.00003 over at 640 x 400 and the page scrolled.)
        let room = room - (nt - top) - 0.5;
        let r0 = |need: f32| Rect::new(nx, nt, nw, (bottom - nt).max(260.0 * s).max(need).min(room));
        if let Some(t) = hot_try.and_then(|i| b.to_try.get(i)) {
            let need = (34.0 + 30.0 + 46.0) * s + Self::count(c, Weight::Medium, 16.0 * s, tw, &t.text) * 23.0 * s;
            let r = r0(need);
            self.glass(r, c, s);
            let px = r.x + 18.0 * s;
            let (tag, ink) = if t.tried { ("A thing to try, ticked", MUTED) } else { ("A thing to try", ACCENT) };
            c.text(Weight::SemiBold, 13.5 * s, (px, r.y + 34.0 * s), Align::Left, tag, ink);
            self.lines(c, Weight::Medium, 16.0 * s, (px, r.y + 64.0 * s), tw, 23.0 * s, &t.text, TEXT);
            c.text_fit(Weight::Medium, 13.0 * s, (px, r.bottom() - 18.0 * s), Align::Left, "A click ticks it: the game remembers it on this PC", tw, MUTED);
            return bottom.max(r.bottom());
        }
        let Some(l) = told.or(first_line).map(|i| &b.news[i]) else { return bottom.max(nt) };
        let fixed = (34.0 + 30.0 + 10.0 + 46.0) * s + if l.try_it.is_empty() { 0.0 } else { 30.0 * s };
        let need = |c: &Canvas, k: f32| fixed + Self::count(c, Weight::Medium, 16.0 * k * s, tw, &l.sees) * 23.0 * k * s + Self::count(c, Weight::Medium, 15.0 * k * s, tw, &l.try_it) * 22.0 * k * s;
        let k = [1.0, 0.92, 0.84].into_iter().find(|&k| need(c, k) <= room).unwrap_or(0.84);
        let r = r0(need(c, k));
        self.glass(r, c, s);
        let px = r.x + 18.0 * s;
        let mut y = r.y + 34.0 * s;
        let (tag, ink) = if l.new { ("New since you last played", ACCENT) } else { ("On a build you have played", MUTED) };
        c.text(Weight::SemiBold, 13.5 * s, (px, y), Align::Left, tag, ink);
        y += 30.0 * s;
        // (Cut to the pane if the smallest size still runs over.)
        let foot = r.bottom() - 46.0 * s;
        let most = |y: f32, lead: f32| ((foot - y) / lead).floor().max(1.0) as usize + 1;
        y += self.lines_most(c, 16.0 * k * s, (px, y), tw, 23.0 * k * s, &l.sees, TEXT, most(y, 23.0 * k * s)) + 10.0 * s;
        if !l.try_it.is_empty() && y + 30.0 * s <= foot {
            c.text(Weight::SemiBold, 13.5 * s, (px, y), Align::Left, "How to try it", MUTED);
            y += 26.0 * s;
            self.lines_most(c, 15.0 * k * s, (px, y), tw, 22.0 * k * s, &l.try_it, [201, 210, 219, 255], most(y, 22.0 * k * s));
        }
        c.text_fit(Weight::Medium, 13.0 * s, (px, r.bottom() - 18.0 * s), Align::Left, &format!("{}  ·  {}", l.lane, l.date), tw, MUTED);
        bottom.max(r.bottom())
    }

    /// The Runs page (Direction 11-24): the best time on each planet over
    /// the runs kept, then the runs that ended, newest first, one a row (a
    /// page of them if they outgrow the screen), and beside them the one
    /// under the cursor (else the keyboard's) in full: how it ended, its
    /// planets with their times, and what the squad held.
    fn runs_page(&mut self, c: &mut Canvas, x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let runs = std::mem::take(&mut self.runs);
        let bottom = self.runs_drawn(c, &runs, x, top, s, focus);
        self.runs = runs;
        bottom
    }

    fn runs_drawn(&mut self, c: &mut Canvas, runs: &[PastRun], x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let n = runs.len();
        let (lw, nw) = self.split(c, x, s);
        let room = self.room(c, top, s);
        // The best times: a cell a planet, four a row.
        let best = best_times(runs, crate::mould::run::PLANETS as usize);
        let cols = 4;
        let cell_h = 50.0 * s;
        let bp = Rect::new(x, top, lw, 42.0 * s + best.len().div_ceil(cols) as f32 * cell_h + 6.0 * s);
        self.glass(bp, c, s);
        c.text(Weight::SemiBold, 15.0 * s, (bp.x + 20.0 * s, bp.y + 28.0 * s), Align::Left, "Best time on each planet", ACCENT);
        let cw = (bp.w - 24.0 * s) / cols as f32;
        for (k, b) in best.iter().enumerate() {
            let cell = Rect::new(bp.x + 12.0 * s + (k % cols) as f32 * cw + 4.0 * s, bp.y + 42.0 * s + (k / cols) as f32 * cell_h, cw - 8.0 * s, cell_h - 8.0 * s);
            c.rrect(cell, 8.0 * s, [255, 255, 255, if b.is_some() { 14 } else { 6 }]);
            c.text(Weight::Medium, 12.5 * s, (cell.x + 10.0 * s, cell.y + 16.0 * s), Align::Left, &format!("Planet {}", k + 1), MUTED);
            let (t, ink) = b.map_or(("not won yet".to_string(), [110, 120, 132, 255]), |t| (RunView::clock(t), TEXT));
            let px = if b.is_some() { 17.0 * s } else { 13.0 * s };
            c.text_fit(Weight::SemiBold, px, (cell.x + 10.0 * s, cell.y + 35.0 * s), Align::Left, &t, cell.w - 16.0 * s, ink);
        }
        // The runs, a row each: when, how it ended, planets freed, time.
        let lt = bp.bottom() + 14.0 * s;
        let (rh, cap) = (40.0 * s, 40.0 * s);
        let per = ((room - (lt - top) - cap - 12.0 * s) / rh).floor().max(1.0) as usize;
        if let Some(Hit::PastRun(i)) = focus {
            self.sheet = i / per;
            self.run_pick = i;
        }
        let (shown, pages) = sheet_of(n, per, self.sheet);
        (self.sheets, self.per) = (pages, per);
        self.sheet = self.sheet.min(pages - 1);
        let first = shown.start;
        let panel = Rect::new(x, lt, lw, cap + shown.len().max(1) as f32 * rh + 12.0 * s);
        self.glass(panel, c, s);
        c.text_fit(Weight::SemiBold, 15.0 * s, (panel.x + 20.0 * s, panel.y + 28.0 * s), Align::Left, &format!("{n} run{} ended, newest first", if n == 1 { "" } else { "s" }), panel.w - 40.0 * s, MUTED);
        let date_w = c.atlas.measure(Weight::Medium, 13.5 * s, "00-00 00:00") + 14.0 * s;
        let chip_w = c.atlas.measure(Weight::SemiBold, 12.5 * s, "GIVEN UP") + 16.0 * s;
        let time_w = c.atlas.measure(Weight::SemiBold, 15.0 * s, "0:00:00") + 4.0 * s;
        let mut told = None;
        let mut y = panel.y + cap + 4.0 * s;
        for i in shown {
            let r = &runs[i];
            let row = Rect::new(panel.x + 8.0 * s, y, panel.w - 16.0 * s, rh - 4.0 * s);
            let focused = focus == Some(Hit::PastRun(i));
            let hot = self.hover.is_some_and(|p| row.contains(p));
            if focused || hot {
                c.rrect(row, 9.0 * s, [255, 255, 255, if focused { 22 } else { 12 }]);
            }
            if focused {
                c.outline(row, 9.0 * s, 1.5 * s, ACCENT);
            }
            if hot || (focused && told.is_none()) {
                told = Some(i);
            }
            let base = row.y + row.h / 2.0 + 5.5 * s;
            let mut tx = row.x + 10.0 * s;
            c.text(Weight::Medium, 13.5 * s, (tx, base), Align::Left, r.date.get(5..16).unwrap_or(&r.date), MUTED);
            tx += date_w;
            let (word, ink) = match r.end.as_str() {
                "won" => ("WON", [255, 196, 72, 255]),
                "lost" => ("LOST", BAD),
                _ => ("GIVEN UP", MUTED),
            };
            let chip = Rect::new(tx, row.y + (row.h - 20.0 * s) / 2.0, chip_w, 20.0 * s);
            c.rrect(chip, 10.0 * s, with_alpha(ink, 0.16));
            c.text(Weight::SemiBold, 12.5 * s, (chip.x + chip.w / 2.0, chip.y + 14.5 * s), Align::Centre, word, ink);
            tx += chip_w + 12.0 * s;
            c.text(Weight::SemiBold, 15.0 * s, (row.right() - 10.0 * s, base), Align::Right, &RunView::clock(r.played), TEXT);
            let what = format!("{} of {} planets freed", r.freed(), r.planets.len());
            c.text_fit(Weight::Medium, 15.0 * s, (tx, base), Align::Left, &what, row.right() - 20.0 * s - time_w - tx, [201, 210, 219, 255]);
            self.hits.push((row, Hit::PastRun(i)));
            y += rh;
        }
        // The run told in full.
        // (With the focus on "Play this run again", the run it plays.)
        let picked = (focus == Some(Hit::Replay) && self.run_pick < n).then_some(self.run_pick);
        let Some(r) = told.or(picked).or((n > 0).then_some(first)).map(|i| &runs[i]) else { return panel.bottom() };
        let tw = nw - 36.0 * s;
        let stops = r.stops();
        let held: Vec<(&str, String)> = [("Guns", &r.guns), ("Cards", &r.cards), ("Devices", &r.bodies), ("Relics", &r.relics)]
            .into_iter()
            .map(|(k, v)| (k, if v.is_empty() { "none".to_string() } else { v.join(", ") }))
            .collect();
        let held_h: f32 = held.iter().map(|(_, v)| Self::count(c, Weight::Medium, 14.0 * s, tw - 70.0 * s, v).max(1.0) * 20.0 * s + 4.0 * s).sum();
        let why_h = Self::count(c, Weight::Medium, 15.0 * s, tw, &r.why) * 22.0 * s;
        let row_h = 21.0 * s;
        let need = |rows: usize| 34.0 * s + 26.0 * s + why_h + 30.0 * s + 44.0 * s + rows as f32 * row_h + 30.0 * s + 26.0 * s + held_h + 4.0 * s;
        // The planets in two columns where one would run the pane under
        // the hint (at 250% on 2160 lines the pane scrolled to reach what
        // the squad held: the 4K films, 11-24).
        // Where two still run over (a small window at 200%), the strip
        // alone tells the planets, and what the squad held is cut to the
        // pane.
        let cols = if need(stops.len()) <= room { 1 } else { 2 };
        let per_col = if cols == 1 || need(stops.len().div_ceil(2)) <= room { stops.len().div_ceil(cols) } else { 0 };
        let need = need(per_col) - if per_col == 0 { 30.0 * s } else { 0.0 };
        let pane = Rect::new(x + lw + 20.0 * s, top, nw, need.max(bp.h + 14.0 * s + panel.h).min(room - 0.5));
        self.glass(pane, c, s);
        let px = pane.x + 18.0 * s;
        let mut y = pane.y + 34.0 * s;
        let ink = match r.end.as_str() {
            "won" => [255, 196, 72, 255],
            "lost" => BAD,
            _ => TEXT,
        };
        c.text_fit(Weight::SemiBold, 18.0 * s, (px, y), Align::Left, &r.title(), tw, ink);
        y += 26.0 * s;
        y += self.lines(c, Weight::Medium, 15.0 * s, (px, y), tw, 22.0 * s, &r.why, TEXT);
        y += 4.0 * s;
        c.text_fit(Weight::Medium, 13.5 * s, (px, y), Align::Left, &format!("{}  ·  played {}  ·  seed {}", r.date, RunView::clock(r.played), r.seed), tw, MUTED);
        y += 14.0 * s;
        let strip = Rect::new(px, y, tw, 30.0 * s);
        let tip = run_strip(c, &stops, strip, self.hover, s);
        y = strip.bottom() + 14.0 * s;
        // Each planet: its number, name and slime, its time, its stars.
        // (Room at the right for the stars, a gap from the time.)
        let sw_ = 3.0 * (3.2 * s + 2.4 * s) + 16.0 * s;
        let top_y = y;
        let col_w = (tw - 20.0 * s * (cols - 1) as f32) / cols as f32;
        for (k, (p, st)) in r.planets.iter().zip(&stops).enumerate().take(if per_col > 0 { usize::MAX } else { 0 }) {
            let (px, tw) = (px + (k / per_col) as f32 * (col_w + 20.0 * s), col_w);
            let y = top_y + (k % per_col) as f32 * row_h;
            let base = y + 14.5 * s;
            let ink = if p.stars.is_some() { TEXT } else if st.lost { BAD } else { MUTED };
            c.text(Weight::SemiBold, 13.0 * s, (px, base), Align::Left, &(k + 1).to_string(), MUTED);
            let when = match (p.secs, p.stars, st.lost) {
                (Some(t), _, _) => RunView::clock(t),
                (None, Some(_), _) => "?".into(),
                (None, None, true) => "lost".into(),
                _ => String::new(),
            };
            let right = px + tw - sw_;
            c.text(Weight::Medium, 13.5 * s, (right, base), Align::Right, &when, ink);
            let name_room = right - 60.0 * s - (px + 22.0 * s);
            let name = format!("{}  {}", p.name, p.slime);
            // (Down to 12.5, then the slime's name is cut, then the
            // planet's: two columns at 250% on 2160 lines.)
            let npx = fit_px(c, &name, 13.5 * s, 12.5 * s, name_room);
            c.text_fit(Weight::Medium, npx, (px + 22.0 * s, base), Align::Left, &p.name, name_room, ink);
            let nw2 = c.atlas.measure(Weight::Medium, npx, &format!("{}  ", p.name));
            if name_room - nw2 > 24.0 * s {
                c.text_fit(Weight::Medium, npx, (px + 22.0 * s + nw2, base), Align::Left, &p.slime, name_room - nw2, MUTED);
            }
            if let Some(w) = p.stars {
                star_dots(c, (px + tw - 9.0 * s, y + 8.0 * s), w, s);
            }
        }
        y = top_y + per_col as f32 * row_h + if per_col > 0 { 30.0 * s } else { 0.0 };
        if y + 26.0 * s + 20.0 * s <= pane.bottom() {
            c.text(Weight::SemiBold, 13.5 * s, (px, y), Align::Left, "What the squad held", MUTED);
        }
        y += 26.0 * s;
        for (k, v) in &held {
            if y + 6.0 * s > pane.bottom() - 8.0 * s {
                break;
            }
            c.text(Weight::SemiBold, 14.0 * s, (px, y), Align::Left, k, [201, 210, 219, 255]);
            let most = ((pane.bottom() - 8.0 * s - y) / (20.0 * s)).floor().max(1.0) as usize;
            let h = self.lines_most(c, 14.0 * s, (px + 70.0 * s, y), tw - 70.0 * s, 20.0 * s, v, if v == "none" { MUTED } else { TEXT }, most);
            y += h.max(20.0 * s) + 4.0 * s;
        }
        if let Some((at, t)) = tip {
            strip_tip(c, at, &t, s);
        }
        panel.bottom().max(pane.bottom())
    }

    fn met_page(&mut self, c: &mut Canvas, x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let met = std::mem::take(&mut self.met);
        let bottom = self.met_drawn(c, &met, x, top, s, focus);
        self.met = met;
        bottom
    }

    /// The Field notes page (2026-12-01): the Slimes met page's tiles and
    /// pane, a tile per combo (`Met::group` 3).
    fn notes_page(&mut self, c: &mut Canvas, x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let notes = std::mem::take(&mut self.notes);
        let bottom = self.met_drawn(c, &notes, x, top, s, focus);
        self.notes = notes;
        bottom
    }

    /// The Slimes met page: each slime and threat as a tile (its still, its
    /// name, how it went), in three sections, the ones not met greyed; the
    /// one under the cursor (else the keyboard's) told in full beside them.
    fn met_drawn(&mut self, c: &mut Canvas, met: &[Met], x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let (lw, nw) = self.split(c, x, s);
        let n = met.len();
        let k = met.iter().filter(|m| m.met).count();
        // Tiles at least 150 units wide, three to six a row. (Tried: more
        // a row where that put the grid on one page; the tiles then shrank
        // as the UI size grew, against what the UI size is for.)
        let inner = lw - 32.0 * s;
        let gap = 10.0 * s;
        let ratio = crate::world::canvas::STILL_H as f32 / crate::world::canvas::STILL_W as f32;
        let sections: Vec<(&str, Vec<usize>)> = [(0u8, "Slimes"), (1, "Threats"), (2, "Mini-bosses"), (3, "Combos")].into_iter().map(|(g, name)| (name, (0..n).filter(|&i| met[i].group == g).collect::<Vec<_>>())).filter(|(_, v)| !v.is_empty()).collect();
        let cols = (((inner + gap) / (150.0 * s + gap)).floor() as usize).clamp(3, 6);
        let tw = (inner - gap * (cols - 1) as f32) / cols as f32;
        let ph = (tw - 8.0 * s) * ratio;
        let th = ph + 4.0 * s + 44.0 * s;
        // The grid as lines, a section's heading or a row of its tiles,
        // a page of them where they outgrow the screen (at 250% on 2160
        // lines the page scrolled with the third row of slimes cut: the
        // 4K films, 11-24). A heading never ends a page, and a page that
        // starts inside a section says its heading again.
        let room = self.room(c, top, s);
        let (head_h, row_h) = (30.0 * s, th + gap);
        let lines: Vec<(usize, Option<usize>)> = sections.iter().enumerate().flat_map(|(si, (_, v))| std::iter::once((si, None)).chain((0..v.len().div_ceil(cols)).map(move |r| (si, Some(r))))).collect();
        let h_of = |l: &(usize, Option<usize>)| if l.1.is_none() { head_h } else { row_h };
        let col = (room - 50.0 * s).max(2.0 * head_h + row_h);
        let mut first = vec![0usize];
        let mut used = 0.0f32;
        for (k, l) in lines.iter().enumerate() {
            if used + h_of(l) > col && used > 0.0 {
                let at = if k > 0 && lines[k - 1].1.is_none() && first.last() != Some(&(k - 1)) { k - 1 } else { k };
                first.push(at);
                used = lines[at..k].iter().map(h_of).sum::<f32>() + if lines[at].1.is_some() { head_h } else { 0.0 };
            }
            used += h_of(l);
        }
        if let Some(Hit::Seen(i)) = focus {
            let at = sections.iter().enumerate().find_map(|(si, (_, v))| v.iter().position(|&e| e == i).map(|j| (si, j / cols)));
            let line = at.and_then(|(si, r)| lines.iter().position(|l| *l == (si, Some(r)))).unwrap_or(0);
            self.sheet = first.iter().rposition(|&f| f <= line).unwrap_or(0);
        }
        self.sheets = first.len();
        self.sheet = self.sheet.min(self.sheets - 1);
        let (from, to) = (first[self.sheet], first.get(self.sheet + 1).copied().unwrap_or(lines.len()));
        // Where a page turn puts the keyboard: each page's first tile.
        self.try_first = first.iter().map(|&f| lines[f..].iter().find_map(|&(si, r)| r.map(|r| sections[si].1[r * cols])).unwrap_or(0)).collect();
        let again = lines.get(from).filter(|l| l.1.is_some()).map(|l| (l.0, None));
        let shown: Vec<(usize, Option<usize>)> = again.into_iter().chain(lines[from..to].iter().copied()).collect();
        let body_h: f32 = shown.iter().map(h_of).sum();
        let panel = Rect::new(x, top, lw, 44.0 * s + body_h + 6.0 * s);
        self.glass(panel, c, s);
        let head = if met.iter().all(|m| m.group == 3) { format!("{k} of {n} combos seen on this PC; each blank names one card and a clue") } else { format!("{k} of {n} met on this PC; the grey ones are still ahead") };
        c.text_fit(Weight::SemiBold, 15.0 * s, (panel.x + 20.0 * s, panel.y + 28.0 * s), Align::Left, &head, panel.w - 40.0 * s, MUTED);
        let mut told = None;
        let mut y = panel.y + 44.0 * s;
        for &(si, r) in &shown {
            let (name, idx) = &sections[si];
            let Some(r) = r else {
                let seen = idx.iter().filter(|&&i| met[i].met).count();
                c.text(Weight::SemiBold, 13.5 * s, (panel.x + 16.0 * s, y + 18.0 * s), Align::Left, &format!("{name}  ·  {seen} of {}", idx.len()), [201, 210, 219, 255]);
                y += head_h;
                continue;
            };
            for (j, &i) in idx.iter().enumerate().skip(r * cols).take(cols) {
                let m = &met[i];
                let tile = Rect::new(panel.x + 16.0 * s + (j % cols) as f32 * (tw + gap), y, tw, th);
                let focused = focus == Some(Hit::Seen(i));
                let hot = self.hover.is_some_and(|p| tile.contains(p));
                c.rrect(tile, 10.0 * s, [255, 255, 255, if focused { 22 } else if hot { 14 } else { 7 }]);
                if focused {
                    c.outline(tile, 10.0 * s, 1.5 * s, ACCENT);
                }
                if hot || (focused && told.is_none()) {
                    told = Some(i);
                }
                let pic = Rect::new(tile.x + 4.0 * s, tile.y + 4.0 * s, tile.w - 8.0 * s, ph);
                match (m.live, m.still) {
                    (Some((slot, w, h)), _) => c.live_cut(pic, 7.0 * s, slot, (w, h), 255),
                    (None, Some(cell)) => c.still(pic, 7.0 * s, cell, if m.met { 0.0 } else { 0.85 }, if m.met { 255 } else { 150 }),
                    (None, None) => {
                        // A blank field note: no picture, its known side.
                        c.rrect(pic, 7.0 * s, [18, 21, 25, 255]);
                        if m.group == 3 {
                            c.text_fit(Weight::SemiBold, 13.0 * s, (pic.x + pic.w / 2.0, pic.y + pic.h / 2.0 + 5.0 * s), Align::Centre, &m.kind, pic.w - 16.0 * s, [112, 120, 130, 255]);
                        }
                    }
                }
                let ink = if m.met { TEXT } else { [120, 128, 138, 255] };
                c.text_fit(Weight::SemiBold, 14.0 * s, (tile.x + 10.0 * s, pic.bottom() + 20.0 * s), Align::Left, &m.name, tile.w - 20.0 * s, ink);
                let how = if let Some(l) = &m.line {
                    l.clone()
                } else if !m.met {
                    "not met yet".to_string()
                } else if m.beaten + m.won == 0 {
                    "met".to_string()
                } else {
                    format!("beaten {}  ·  it won {}", m.beaten, m.won)
                };
                c.text_fit(Weight::Medium, 12.5 * s, (tile.x + 10.0 * s, pic.bottom() + 37.0 * s), Align::Left, &how, tile.w - 20.0 * s, MUTED);
                self.hits.push((tile, Hit::Seen(i)));
            }
            y += row_h;
        }
        // The one told in full: its still large, what it is, its words, and
        // how it went.
        let Some(m) = told.or((n > 0).then_some(0)).map(|i| &met[i]) else { return panel.bottom() };
        let tw2 = nw - 36.0 * s;
        let words_h = Self::count(c, Weight::Medium, 15.0 * s, tw2, &m.words) * 22.0 * s;
        // A field note's own last lines, else the beaten and won pair.
        let tail_h: f32 = if m.tail.is_empty() { 2.0 * 22.0 * s } else { m.tail.iter().map(|l| Self::count(c, Weight::Medium, 14.0 * s, tw2, l) * 21.0 * s).sum() };
        let rest = 18.0 * s + 40.0 * s + 22.0 * s + 34.0 * s + words_h + 34.0 * s + tail_h + 12.0 * s;
        // The still as wide as the pane, lower where the pane would run
        // under the hint (the 4K films, 11-24), its shape kept.
        let ratio = crate::world::canvas::STILL_H as f32 / crate::world::canvas::STILL_W as f32;
        let big = (tw2 * ratio).min(room - 0.5 - rest).max(60.0 * s);
        let need = rest + big;
        let pane = Rect::new(x + lw + 20.0 * s, top, nw, need);
        self.glass(pane, c, s);
        let px = pane.x + 18.0 * s;
        let pic = Rect::new(px, pane.y + 18.0 * s, big / ratio, big);
        match (m.live, m.still) {
            (Some((slot, w, h)), _) => c.live_cut(pic, 10.0 * s, slot, (w, h), 255),
            (None, Some(cell)) => c.still(pic, 10.0 * s, cell, if m.met { 0.0 } else { 0.85 }, if m.met { 255 } else { 150 }),
            (None, None) => c.rrect(pic, 10.0 * s, [18, 21, 25, 255]),
        }
        let mut y = pic.bottom() + 34.0 * s;
        c.text_fit(Weight::SemiBold, 19.0 * s, (px, y), Align::Left, &m.name, tw2, if m.met { TEXT } else { [150, 158, 168, 255] });
        y += 22.0 * s;
        c.text_fit(Weight::Medium, 13.5 * s, (px, y), Align::Left, &m.kind, tw2, MUTED);
        y += 34.0 * s;
        c.text(Weight::SemiBold, 13.5 * s, (px, y), Align::Left, &m.said, ACCENT);
        y += 24.0 * s;
        y += self.lines(c, Weight::Medium, 15.0 * s, (px, y), tw2, 22.0 * s, &m.words, TEXT);
        y += 12.0 * s;
        if !m.tail.is_empty() {
            for l in &m.tail {
                y += self.lines(c, Weight::Medium, 14.0 * s, (px, y), tw2, 21.0 * s, l, if m.met { TEXT } else { MUTED });
            }
        } else if m.met {
            let line = |n: u32, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
            c.text_fit(Weight::Medium, 14.0 * s, (px, y), Align::Left, &format!("Beaten: {} with it there", line(m.beaten, "planet", "planets")), tw2, TEXT);
            y += 22.0 * s;
            c.text_fit(Weight::Medium, 14.0 * s, (px, y), Align::Left, &format!("Won: {} it took from you", line(m.won, "planet", "planets")), tw2, if m.won > 0 { BAD } else { TEXT });
        } else {
            c.text_fit(Weight::Medium, 14.0 * s, (px, y), Align::Left, "Not met yet on this PC", tw2, MUTED);
        }
        panel.bottom().max(pane.bottom())
    }

    /// Wrapped text of at most `most` lines from a first baseline at `at`,
    /// the last ending in an ellipsis when it was cut; the height it took.
    #[allow(clippy::too_many_arguments)]
    fn lines_most(&self, c: &mut Canvas, px: f32, at: (f32, f32), max: f32, lead: f32, text: &str, colour: Rgba, most: usize) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let mut lines = c.wrap(Weight::Medium, px, max, text);
        if lines.len() > most {
            lines.truncate(most.max(1));
            if let Some(l) = lines.last_mut() {
                while !l.is_empty() && c.atlas.measure(Weight::Medium, px, &format!("{l}…")) > max {
                    l.pop();
                }
                l.push('…');
            }
        }
        for (k, l) in lines.iter().enumerate() {
            c.text(Weight::Medium, px, (at.0, at.1 + k as f32 * lead), Align::Left, l, colour);
        }
        lines.len() as f32 * lead
    }

    /// **The things to try** (the build page's second tab; the Direction
    /// lane's list, at most five, the most important first): each in
    /// full, wrapped, with a tick the game remembers on this PC. A click
    /// anywhere on a row, or Enter, ticks it. Rows are as tall as their
    /// text, so the list pages by height like the key list.
    fn try_page(&mut self, c: &mut Canvas, x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let Some(b) = self.build.clone() else { return top };
        let w = (c.screen.0 as f32 - 2.0 * x).min(920.0 * s);
        let room = self.room(c, top, s);
        let cap = 40.0 * s;
        let (px, lead) = (16.0 * s, 23.0 * s);
        // The text starts right of the tick box.
        let tx = 54.0 * s;
        let tw = w - 16.0 * s - tx - 18.0 * s;
        let heights: Vec<f32> = b.to_try.iter().map(|t| c.wrap(Weight::Medium, px, tw, &t.text).len() as f32 * lead + 20.0 * s).collect();
        let col_h = room - cap - 12.0 * s;
        let mut first = vec![0usize];
        let mut used = 0.0f32;
        for (i, h) in heights.iter().enumerate() {
            if used + h > col_h && used > 0.0 {
                first.push(i);
                used = 0.0;
            }
            used += h;
        }
        if let Some(Hit::Try(i)) = focus {
            self.sheet = first.iter().rposition(|&f| f <= i).unwrap_or(0);
        }
        self.sheets = first.len();
        self.sheet = self.sheet.min(self.sheets - 1);
        let (from, to) = (first[self.sheet], first.get(self.sheet + 1).copied().unwrap_or(heights.len()));
        self.try_first = first;
        let used: f32 = heights[from..to].iter().sum();
        let panel = Rect::new(x, top, w, (cap + used.max(40.0 * s) + 12.0 * s).min(room));
        self.glass(panel, c, s);
        let says = if b.to_try.is_empty() { "Nothing is on the list right now" } else { "The most important first. Tick what you have tried: the game remembers it on this PC" };
        c.text_fit(Weight::SemiBold, 15.0 * s, (panel.x + 20.0 * s, panel.y + 28.0 * s), Align::Left, says, panel.w - 40.0 * s, MUTED);
        let mut y = panel.y + cap + 4.0 * s;
        for (i, (t, &h)) in b.to_try.iter().zip(&heights).enumerate().take(to).skip(from) {
            let row = Rect::new(panel.x + 8.0 * s, y, panel.w - 16.0 * s, h - 4.0 * s);
            let focused = focus == Some(Hit::Try(i));
            let hot = self.hover.is_some_and(|p| row.contains(p));
            if focused || hot {
                c.rrect(row, 9.0 * s, [255, 255, 255, if focused { 22 } else { 12 }]);
            }
            if focused {
                c.outline(row, 9.0 * s, 1.5 * s, ACCENT);
            }
            let tick = Rect::new(row.x + 14.0 * s, row.y + 8.0 * s, 22.0 * s, 22.0 * s);
            if t.tried {
                c.rrect(tick, 6.0 * s, with_alpha(GOOD, 0.22));
                c.outline(tick, 6.0 * s, 1.5 * s, GOOD);
                c.icon(Icon::Check, (tick.x + 3.0 * s, tick.y + 3.0 * s), 16.0 * s, GOOD);
            } else {
                c.outline(tick, 6.0 * s, 1.5 * s, if hot || focused { TEXT } else { MUTED });
            }
            c.paragraph(Weight::Medium, px, (row.x + tx, row.y + 25.0 * s), tw, lead, &t.text, if t.tried { MUTED } else { TEXT });
            self.hits.push((row, Hit::Try(i)));
            y += h;
        }
        panel.bottom()
    }

    /// The key list, the Options page's last tab (also F1 or ?): two
    /// columns where there is room, each line wrapped, a page at a time
    /// (Left/Right or the arrows under it). It scrolled until 11-15.
    fn keys_page(&mut self, c: &mut Canvas, x: f32, top: f32, _w: f32, s: f32) -> f32 {
        let rows = self.keys.clone();
        let avail = c.screen.0 as f32 - 2.0 * x;
        let room = self.room(c, top, s);
        let gap = 28.0 * s;
        // Two columns down to 788 units across (a 1280-wide screen at
        // 200% is 984 units: at 440 a column it drew one, four pages).
        let cols = if avail >= 2.0 * 380.0 * s + gap { 2 } else { 1 };
        let col_w = (avail - (cols - 1) as f32 * gap) / cols as f32;
        // The key's column: most keys are short, and a narrower one wraps
        // fewer of the longer descriptions (0.36 and 210 drew three pages
        // at 200% on 1080 lines, two now).
        let kw = (col_w * 0.3).min(180.0 * s);
        let (px, lead) = (15.0 * s, 21.0 * s);
        // Each row's height: its longer side, wrapped. A row with no words
        // is a group's heading (polish review finding 11, 11-24): a gap
        // above it and its name, small.
        let head_h = lead + 12.0 * s;
        let heights: Vec<f32> = rows
            .iter()
            .map(|(k, w)| {
                if w.is_empty() {
                    return head_h;
                }
                let a = c.wrap(Weight::SemiBold, px, kw - 12.0 * s, k).len();
                let b = c.wrap(Weight::Medium, px, col_w - kw - 24.0 * s, w).len();
                a.max(b) as f32 * lead + 5.0 * s
            })
            .collect();
        // Fill pages: column by column, each as tall as the room.
        let col_h = room - 36.0 * s;
        let mut sheets: Vec<Vec<(usize, usize, f32)>> = vec![Vec::new()];
        let (mut col, mut y) = (0usize, 0.0f32);
        for (i, h) in heights.iter().enumerate() {
            // A heading goes with the row under it, never last in a column.
            let with = if rows[i].1.is_empty() { heights.get(i + 1).copied().unwrap_or(0.0) } else { 0.0 };
            if y + h + with > col_h && y > 0.0 {
                col += 1;
                y = 0.0;
                if col == cols {
                    sheets.push(Vec::new());
                    col = 0;
                }
            }
            sheets.last_mut().unwrap().push((i, col, y));
            y += h;
        }
        self.sheets = sheets.len();
        self.sheet = self.sheet.min(self.sheets - 1);
        let shown = &sheets[self.sheet];
        let used = shown.iter().map(|&(i, _, y)| y + heights[i]).fold(0.0f32, f32::max);
        let panel = Rect::new(x, top, avail, used + 36.0 * s);
        self.glass(panel, c, s);
        for &(i, col, y) in shown {
            let (k, w) = &rows[i];
            let cx = panel.x + 20.0 * s + col as f32 * (col_w + gap);
            let by = panel.y + 28.0 * s + y;
            if w.is_empty() {
                // At a column's top no gap above it.
                let hy = if y > 0.0 { by + 12.0 * s } else { by };
                c.text(Weight::SemiBold, 12.5 * s, (cx, hy), Align::Left, &k.to_uppercase(), MUTED);
                c.rrect(Rect::new(cx, hy + 6.0 * s, col_w - 24.0 * s, s.max(1.0)), 0.0, [255, 255, 255, 22]);
                continue;
            }
            c.paragraph(Weight::SemiBold, px, (cx, by), kw - 12.0 * s, lead, k, ACCENT);
            c.paragraph(Weight::Medium, px, (cx + kw, by), col_w - kw - 24.0 * s, lead, w, TEXT);
        }
        panel.bottom()
    }

    /// **Change keys** (Direction 11-24): each key that can move, a chip
    /// with the key pressed for it now and what it does, in columns a page
    /// at a time. A click (or Enter) on a row waits for a key; that key
    /// takes the row's job and its own old job moves to the row's old key
    /// (`world::keys`). A key moved off its default says which it was.
    fn bind_page(&mut self, c: &mut Canvas, x: f32, top: f32, s: f32, focus: Option<Hit>) -> f32 {
        let n = self.binds.len();
        let avail = c.screen.0 as f32 - 2.0 * x;
        let room = self.room(c, top, s);
        let gap = 28.0 * s;
        let cols = ((avail + gap) / (360.0 * s + gap)).floor().clamp(1.0, 3.0) as usize;
        let col_w = (avail - (cols - 1) as f32 * gap) / cols as f32;
        let rh = 38.0 * s;
        // As many rows to a column as the room takes, then spread evenly
        // over the pages and columns (27 keys in 3 columns of 9 on a wide
        // screen, not two of 24 and 3 beside an empty one).
        let most = ((room - 36.0 * s) / rh).floor().max(1.0) as usize;
        let pages = n.div_ceil(most * cols).max(1);
        let per_col = n.div_ceil(pages * cols).clamp(1, most);
        let per = per_col * cols;
        if let Some(Hit::Bind(i)) = focus {
            self.sheet = i / per;
        }
        let (shown, pages) = sheet_of(n, per, self.sheet);
        (self.sheets, self.per) = (pages, per);
        self.sheet = self.sheet.min(pages - 1);
        let rows_here = shown.len();
        let used_rows = rows_here.min(per_col).max(1);
        let panel = Rect::new(x, top, avail, used_rows as f32 * rh + 36.0 * s);
        self.glass(panel, c, s);
        let chip_w = 58.0 * s;
        for (k, i) in shown.enumerate() {
            let (col, row) = (k / per_col, k % per_col);
            let r = Rect::new(panel.x + 20.0 * s + col as f32 * (col_w + gap), panel.y + 18.0 * s + row as f32 * rh, col_w - 24.0 * s, rh - 4.0 * s);
            let (meant, what) = self.binds[i].clone();
            let waiting = self.binding == Some(i);
            let focused = focus == Some(Hit::Bind(i));
            let hot = self.hover.is_some_and(|p| r.contains(p));
            if focused || hot || waiting {
                c.rrect(r, 8.0 * s, [255, 255, 255, if waiting { 26 } else { 14 }]);
            }
            if focused || waiting {
                c.outline(r, 8.0 * s, 1.5 * s, ACCENT);
            }
            let now = super::keys::pressed(meant);
            let moved = now != meant;
            let chip = Rect::new(r.x + 6.0 * s, r.y + 4.0 * s, chip_w, r.h - 8.0 * s);
            // Moved keys in amber, so a changed set reads at a glance (and
            // by the "was" beside it, not by colour alone).
            let (fill, ink) = if waiting { ([40, 70, 98, 255], TEXT) } else if moved { ([70, 54, 22, 255], WARN) } else { ([30, 36, 44, 255], ACCENT) };
            c.rrect(chip, 6.0 * s, fill);
            c.outline(chip, 6.0 * s, s.max(1.0), [255, 255, 255, 40]);
            let label = if waiting { "...".to_string() } else { super::ui::raw_key_name(now).unwrap_or_default() };
            c.text(Weight::SemiBold, 15.0 * s, (chip.x + chip.w / 2.0, chip.y + chip.h / 2.0 + 5.5 * s), Align::Centre, &label, ink);
            let was = if moved { super::ui::raw_key_name(meant).map(|k| format!("was {k}")) } else { None };
            let ww = was.as_ref().map_or(0.0, |w| c.atlas.measure(Weight::Medium, 13.0 * s, w) + 12.0 * s);
            if let Some(w) = &was {
                c.text(Weight::Medium, 13.0 * s, (r.right() - 8.0 * s, r.y + r.h / 2.0 + 5.0 * s), Align::Right, w, MUTED);
            }
            let tx = chip.right() + 14.0 * s;
            c.text_fit(Weight::Medium, 15.0 * s, (tx, r.y + r.h / 2.0 + 5.5 * s), Align::Left, &what, r.right() - 8.0 * s - ww - tx, TEXT);
            self.hits.push((r, Hit::Bind(i)));
        }
        panel.bottom()
    }

    /// The pages the last drawn list took: an Options tab, the key list or
    /// the campaign (1 elsewhere). The fit tests'.
    pub fn sheets(&self) -> usize {
        if matches!(self.page, Page::Options | Page::Keys | Page::Missions | Page::Shop | Page::News | Page::Runs | Page::Bind) {
            self.sheets
        } else {
            1
        }
    }

    /// Whether the page last drawn was taller than the screen (it scrolls).
    pub fn scrolls(&self) -> bool {
        self.scroll_max > 0.0
    }

    /// Where `hit` was last drawn (tests and the window's smoke hand).
    fn rect_of(&self, hit: Hit) -> Option<Rect> {
        self.hits.iter().find(|(_, h)| *h == hit).map(|(r, _)| *r)
    }

    /// The centre of the carried gun's slot `k` (0 fires first), as last
    /// drawn (the drag films, `drag=`).
    pub fn slot_at(&self, k: usize) -> Option<(f32, f32)> {
        self.slot_rects.get(k).map(|r| (r.x + r.w / 2.0, r.y + r.h / 2.0))
    }

    /// A point in the bag's area (a gun card dropped there comes out).
    pub fn bag_at(&self) -> Option<(f32, f32)> {
        self.bag.map(|r| (r.x + r.w * 0.75, r.y + r.h / 2.0))
    }

    /// The centre of the button that starts mission `i`, as last drawn.
    pub fn mission_at(&self, i: usize) -> Option<(f32, f32)> {
        self.rect_of(Hit::Mission(i)).map(|r| (r.x + r.w / 2.0, r.y + r.h / 2.0))
    }
}

fn digit(code: KeyCode) -> Option<usize> {
    use KeyCode as K;
    let ds = [K::Digit0, K::Digit1, K::Digit2, K::Digit3, K::Digit4, K::Digit5, K::Digit6, K::Digit7, K::Digit8, K::Digit9];
    ds.iter().position(|&d| d == code)
}

/// **The title as a wordmark** (the polish review, 2026-11-24, finding 9:
/// "Larder World" in the UI's own 26-36 px text read as a placeholder;
/// the name became Plasmodia the same night). Capitals tracked wide in the
/// slime's gold over a soft amber glow, the slime's own light on the dark
/// ground (art direction rule 1); the main page's shade from the top keeps
/// it off a bright crystal in the menu's dish (a dark edge drawn as four
/// offset copies tripped the pages' no-overlapping-text test, and at 100%
/// was not seen). `at` is the baseline's left end.
/// A title the slime itself fills, in the dish, is the bigger next step.
fn wordmark(c: &mut Canvas, name: &str, at: (f32, f32), px: f32, s: f32) {
    const GOLD: Rgba = [255, 196, 72, 255];
    let word = name.to_uppercase();
    let track = 0.16 * px;
    let glyphs: Vec<(String, f32)> = word.chars().map(|ch| {
        let g = ch.to_string();
        let w = c.atlas.measure(Weight::SemiBold, px, &g);
        (g, w)
    }).collect();
    let width = glyphs.iter().map(|g| g.1).sum::<f32>() + track * glyphs.len().saturating_sub(1) as f32;
    // The glow: a soft amber shadow behind the letters' band.
    let cap = 0.73 * px;
    let band = Rect::new(at.0 - 6.0 * s, at.1 - cap - 4.0 * s, width + 12.0 * s, cap + 8.0 * s);
    c.shadow(band, 8.0 * s, 26.0 * s, 0.0, [255, 150, 30, 70]);
    let mut x = at.0;
    for (g, w) in &glyphs {
        c.text(Weight::SemiBold, px, (x, at.1), Align::Left, g, GOLD);
        x += w + track;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The menu's shade laid side by side reads as the forty layers
    /// stacked did: darkest at the edge, as dark there as all of them
    /// over one another, lightening step by step.
    #[test]
    fn a_side_by_side_shade_is_the_stacked_one() {
        let a = |f: f32| (9.0 * (1.0 - f)) as u8 + 2;
        let steps = shade_steps(40, a);
        let stacked = (0..40).fold(0.0f32, |d, k| d + (1.0 - d) * a(k as f32 / 40.0) as f32 / 255.0);
        assert!((steps[39] as f32 - 255.0 * stacked).abs() <= 1.0, "{} vs {}", steps[39], 255.0 * stacked);
        assert!(steps.windows(2).all(|w| w[0] <= w[1]) && steps[0] == a(0.0));
    }

    /// The run's line (Look D, 11-24): under way, won, lost, with its
    /// play time.
    #[test]
    fn run_view_line() {
        let stop = |stars: Option<u8>, here: bool, lost: bool| RunStop { name: "Dreskor".into(), slime: "The Drifter".into(), stars, here, lost };
        let mut v = RunView { stops: vec![stop(Some(2), false, false), stop(Some(3), false, false), stop(None, true, false), stop(None, false, false)], depth: 3, points: 565, played: Some(4350.0), ..RunView::default() };
        assert_eq!(v.line(), "Planet 3 of 4 next: 2 freed, 5 stars, 565 points, played 1:12:30");
        v.mid = true;
        assert!(v.line().starts_with("Planet 3 of 4 under way"));
        v.over = true;
        v.stops[2].lost = true;
        v.played = Some(65.0);
        assert_eq!(v.line(), "2 of 4 planets freed, 5 stars, played 1:05");
        v.won = true;
        v.stops = vec![stop(Some(1), false, false)];
        v.played = None;
        assert_eq!(v.line(), "All 1 planets freed, 1 of 3 stars");
    }

    fn menu() -> StartMenu {
        let missions = (1..=3).map(|i| Entry { stem: format!("{i}-m"), name: format!("M{i}"), says: "Do it".into(), detail: "Fork".into(), glance: None }).collect();
        let options = vec![
            Opt::new("own", "Own mould", &["off", "on"], "off", "off", "A second mould of yours"),
            Opt::new("panic", "Panic", &["0", "1", "2", "4"], "2", "2", "A cut-off part panics"),
        ];
        StartMenu::new("Larder World", missions, options, vec![("A".into(), "Attack".into())])
    }

    /// Draws `m`, scrolled so `hit` is in view.
    fn shown(m: &mut StartMenu, c: &mut Canvas, hit: Hit) {
        c.clear();
        m.draw(c);
        m.reveal(hit);
        c.clear();
        m.draw(c);
    }

    fn click(m: &mut StartMenu, c: &mut Canvas, hit: Hit) -> Vec<StartEvent> {
        shown(m, c, hit);
        let r = m.rect_of(hit).unwrap_or_else(|| panic!("{hit:?} not drawn on {:?}", m.page));
        m.moved(Some((r.x + r.w / 2.0, r.y + r.h / 2.0)));
        assert!(m.button(Button::Left, true).is_empty());
        m.button(Button::Left, false)
    }

    /// **The Experiments tab's cards** (2026-11-19): a tab whose options
    /// are all declared switches draws each whole (its state, lane, date,
    /// what you will see, why it is off) with the count against the
    /// limit; a click on a card's choice sets it, Left/Right still turn
    /// the keyboard's card, Backspace sets it back, and every word fits
    /// the screen at 100% and 200%, two switches on one page.
    #[test]
    fn the_experiments_tab_shows_each_switch_whole() {
        let info = |live| ExpInfo { lane: "Enemy".into(), since: "2026-11-11".into(), sees: "A crystal that is not being eaten slowly fills again".into(), why_off: "To be settled by play on a world that is mostly slime".into(), live };
        for (screen, ui) in [((1280, 800), 1.0), ((1920, 1080), 1.0), ((1920, 1080), 2.0)] {
            let mut m = menu();
            m.options.push(Opt::new("exp:feel", "Shake and hit-stop", &["off", "on"], "off", "on", "").in_tab("Experiments").experiment(ExpInfo { lane: "Squad and arsenal".into(), ..info(true) }));
            m.options.push(Opt::new("exp:crystal_regrow", "Crystals refill", &["off", "on"], "off", "off", "").in_tab("Experiments").experiment(info(false)));
            let mut c = Canvas::new(screen);
            c.ui.user = ui;
            m.show(Page::Options);
            while m.tabs()[m.opt_tab] != "Experiments" {
                m.key(KeyCode::Tab, true);
            }
            c.clear();
            m.draw(&mut c);
            let said = |c: &Canvas, t: &str| c.runs.iter().any(|r| r.text == t);
            for t in ["Built, but not the default game yet", "Shake and hit-stop", "Crystals refill", "ON", "OFF", "2 of 3 allowed  ·  1 on in this game", "YOU WILL SEE", "OFF BECAUSE", "All to defaults"] {
                assert!(said(&c, t), "no {t:?} at {screen:?} {ui}");
            }
            assert!(c.runs.iter().any(|r| r.text == "Enemy  ·  landed 2026-11-11  ·  in play, Esc changes it for the next round"), "at {screen:?} {ui}");
            assert_eq!(m.sheets, 1, "both on one page at {screen:?} {ui}");
            for r in &c.runs {
                assert!(r.x >= 0.0 && r.x + r.w <= screen.0 as f32 + 0.5 && r.base <= screen.1 as f32, "{:?} off the screen at {screen:?} {ui}", r.text);
            }
            // Crystals refill's "on", clicked.
            let i = m.options.iter().position(|o| o.key == "exp:crystal_regrow").unwrap();
            assert!(click(&mut m, &mut c, Hit::Pick(i, 1)).is_empty());
            assert_eq!(m.option("exp:crystal_regrow").map(|o| o.value()), Some("on"));
            assert_eq!(m.rows()[m.focus], Hit::Reset(i), "the card picked takes the focus");
            m.key(KeyCode::Backspace, true);
            assert_eq!(m.option("exp:crystal_regrow").map(|o| o.value()), Some("off"));
            m.key(KeyCode::ArrowRight, true);
            assert_eq!(m.option("exp:crystal_regrow").map(|o| o.value()), Some("on"));
        }
    }

    #[test]
    fn an_option_starts_at_a_given_value_and_keeps_its_default() {
        let o = Opt::new("bullet", "Bullets", &["0", "45"], "45", "30", "");
        assert_eq!((o.value(), o.choices[o.default].as_str(), o.is_default()), ("30", "45", false));
        let o = Opt::new("wither", "Wither", &["0"], "0.01", "0.01", "");
        assert!(o.is_default() && o.choices.len() == 2);
    }

    #[test]
    fn the_keyboard_walks_the_pages() {
        let mut m = menu();
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Run], "the run is first");
        m.key(KeyCode::ArrowDown, true);
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Endless], "endless is second, beside the run");
        m.key(KeyCode::ArrowDown, true);
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Sandbox], "the sandbox is third");
        m.key(KeyCode::ArrowDown, true);
        assert!(m.key(KeyCode::Enter, true).is_empty());
        assert_eq!(m.page, Page::Missions);
        assert_eq!(m.key(KeyCode::Digit2, true), vec![StartEvent::Mission(1)]);
        assert!(m.key(KeyCode::Digit9, true).is_empty(), "no ninth mission");
        m.key(KeyCode::ArrowDown, true);
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Mission(1)]);
        m.key(KeyCode::Escape, true);
        assert_eq!((m.page, m.focus), (Page::Main, 3), "back on the campaign row");
        for _ in 0..4 {
            m.key(KeyCode::ArrowUp, true);
        }
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Quit], "up from the top wraps to quit");
    }

    /// A shop like the run's: `n` bullet cards (the first three in the
    /// gun, half in the bag, the rest on offer) beside eight Squad
    /// upgrades, seven Buildings, five Tools and three guns. Rows 0-7 are
    /// the Squad's, 8-14 Buildings, 15-19 Tools, 20-22 guns (20 carried),
    /// cards from 23.
    /// A gun's stat bars as the game gives them (`menu::profile_bars`).
    fn profile(f: f32) -> Vec<(String, f32, String)> {
        ["Damage", "Fire rate", "Range", "Speed", "Aim"].iter().map(|l| (l.to_string(), f.min(1.0), "12.5/s".to_string())).collect()
    }

    fn shop(n: usize) -> Shop {
        let mut rows = Vec::new();
        let mut add = |group: &str, area: ShopArea, k: usize| {
            let mut r = ShopRow::new(group, area, Icon::Wall, &format!("{group} {k}"));
            (r.about, r.price, r.state, r.ready, r.level) = ("Does it".into(), format!("{}", 100 + k), "0/3".into(), k.is_multiple_of(2), (1, 3));
            if area == ShopArea::Guns {
                r.bars = vec![("Range".into(), 0.5, "24".into()), ("Rate".into(), 0.3 + 0.1 * k as f32, "1.0".into()), ("Budget".into(), 0.4, "10".into()), ("Slots".into(), 0.6, "4".into())];
            }
            r.cost = k as u32 % 4;
            r.on = area == ShopArea::Cards && k < 3 || area == ShopArea::Guns && k == 0;
            // The DPS readouts (2026-11-22): a pill, a column, the pane's
            // bars, and a card with no room; bullet cards' bars.
            r.dps = Some(Dps { stand: 10.0 + k as f32 * 3.5, close: (area != ShopArea::Turrets).then_some(8.0 + k as f32 * 1.5) });
            if area != ShopArea::Upgrades || k < 2 {
                r.stats = profile(0.4 + 0.05 * k as f32);
            }
            r.no_room = area == ShopArea::Cards && k % 3 == 2;
            if area == ShopArea::Cards && k % 2 == 1 {
                r.bars = vec![("Damage".into(), 0.6, "12".into()), ("Speed".into(), 0.4, "x0.8".into()), ("Range".into(), 0.7, "x1.6".into()), ("Aim".into(), 0.5, "x1.0".into())];
            }
            rows.push(r);
        };
        for k in 0..8 {
            add("Squad", ShopArea::Upgrades, k);
        }
        for k in 0..7 {
            add("Buildings", ShopArea::Upgrades, k);
        }
        for k in 0..5 {
            add("Tools", ShopArea::Upgrades, k);
        }
        for k in 0..3 {
            add("Guns", ShopArea::Guns, k);
        }
        for k in 0..n {
            add(if k < n / 2 { BAG } else { "Cards" }, ShopArea::Cards, k);
        }
        Shop { heading: "Planet 2 next".into(), lines: vec!["1 planet freed".into()], purse: "200 points".into(), rows, slots: 4, budget: (6, 10), range: false, from_shop: false, to_range: false, turrets: false, bench: String::new(), field: false, glance: None, pane: None, dps: Some(Dps { stand: 14.0, close: Some(9.0) }), turret_base: None, stats: profile(0.5), run: None, slime: None, beat: None, pin: None, pick_one: false, twist: None, shots: Vec::new(), plain_shot: None, loadouts: Vec::new(), new_loadout: None, was: None, test: None, test_was: None, trial: None }
    }

    /// `shop` with `n` loadouts on its row of cards (2026-11-27), the
    /// longest names the game gives, three of them turrets quick to build,
    /// a "New loadout" card while under six; and an Owned tab of two guns
    /// and three turrets, one in the loadout shown.
    fn with_loadouts(mut shop: Shop, n: usize) -> Shop {
        let holds = ["Scattergun", "Gun turret", "Sprayer", "Lobber", "Nothing yet", "Mine layer"];
        let kinds = ["Gun", "Turret", "Turret", "Turret", "Empty", "Device"];
        for k in 0..n {
            let row = shop.rows.len();
            let mut r = ShopRow::new(LOADOUT_ROW, ShopArea::Upgrades, Icon::Fast, &format!("{}: {}", k + 1, holds[k]));
            (r.ready, r.about) = (k != 1, "Gun turret, 2 cards (quick build). Click to show it in the gun slots.".into());
            shop.rows.push(r);
            let quick = (kinds[k] == "Turret").then(|| {
                let q = shop.rows.len();
                let mut r = ShopRow::new(LOADOUT_ROW, ShopArea::Upgrades, Icon::Fast, "Quick build: off");
                (r.ready, r.about) = (true, "Click to put Loadout 4's lobber on the Build page on a planet.".into());
                shop.rows.push(r);
                (q, (k < 3).then_some(k as u8))
            });
            let roles = match k {
                0 => vec!["Squads".to_string(), "Squad 2".to_string()],
                5 => vec!["Devices".to_string()],
                _ => Vec::new(),
            };
            shop.loadouts.push(LoadoutCard { n: k + 1, holds: holds[k].into(), kind: kinds[k].into(), icon: Icon::Turret, roles, cards: k * 2 % 7, shown: k == 1, row, quick });
        }
        if n < 6 {
            shop.new_loadout = Some(shop.rows.len());
            let mut r = ShopRow::new(LOADOUT_ROW, ShopArea::Upgrades, Icon::Fast, "New loadout");
            (r.ready, r.about) = (true, "An empty loadout: put a gun or a turret and cards in it.".into());
            shop.rows.push(r);
        }
        for k in 0..5 {
            let gun = k < 2;
            let mut r = ShopRow::new(OWNED, if gun { ShopArea::Guns } else { ShopArea::Upgrades }, if gun { Icon::Scattergun } else { Icon::Turret }, ["Scattergun", "Long gun", "Gun turret", "Sprayer", "Lobber"][k]);
            (r.on, r.ready, r.state) = (k == 2, k != 2, ["Loadout 1", "owned", "carried", "Loadout 3", "Loadout 4"][k].into());
            r.bars = vec![("Reach".into(), 0.6, "x1.26".into()), ("Rate".into(), 0.6, "x1.19".into()), ("Over walls".into(), 1.0, "yes".into()), ("Card slots".into(), 0.5, "3".into()), ("Budget".into(), 0.3, "9".into())];
            r.about = "Lays its cards in a strip across the slime's way. In Loadout 3: click to move it to Loadout 2.".into();
            shop.rows.push(r);
        }
        shop
    }

    /// The gun range's armory as the game fills it, with the longest
    /// names: eight guns, twenty bullets on a grid of four shapes by five
    /// payloads, fourteen modifiers on two shelves, `bag` cards in the bag,
    /// a six-slot gun with two in it, and the range's five tools.
    fn armory(bag: usize) -> Shop {
        let mut rows = Vec::new();
        for k in 0..8 {
            let mut r = ShopRow::new("Guns", ShopArea::Guns, Icon::Rifle, ["Rifle", "Carbine", "Long gun", "Scattergun"][k % 4]);
            r.on = k == 0;
            r.state = if k == 0 { "carried" } else if k < 4 { "armory" } else { "free" }.into();
            r.ready = k > 0;
            r.about = "Fast and short, a little wild. More slots. From planet 4.".into();
            r.bars = vec![("Range".into(), 0.5, "24".into()), ("Rate".into(), 0.1 * k as f32, "1.0/s".into()), ("Aim".into(), 0.9, "0.5".into()), ("Budget".into(), 0.4, "10".into()), ("Slots".into(), 0.6, "4".into())];
            if k % 4 == 3 {
                r.bars.insert(3, ("Shots".into(), 0.6, "4".into()));
            }
            rows.push(r);
        }
        let (sets, shells) = (["Standard", "Slug", "Needle", "Buckshot"], ["Bullet", "Blast", "Bomb", "Gas", "Germ"]);
        for (a, set) in sets.iter().enumerate() {
            for (b, shell) in shells.iter().enumerate() {
                let mut r = ShopRow::new("Bullets", ShopArea::Cards, Icon::Blast, &format!("{set} {}", shell.to_lowercase()));
                (r.ready, r.state, r.cost, r.badge) = (true, "free".into(), (a + b) as u32 % 6 + 1, Some(Icon::Slug));
                r.cell = Some(((a as u8, set.to_string()), (b as u8, shell.to_string())));
                r.about = "Puts slime where it hits to sleep. Needle: its own damage, speed, range and spread. Budget 3.".into();
                rows.push(r);
            }
        }
        let mods = ["Thrift", "Scorch", "Smother", "Wide", "Scatter", "Quiet", "Delay", "Thick", "Pierce", "Split", "Bait", "Faster rate", "Spread wide", "Double tap"];
        for (k, name) in mods.iter().enumerate() {
            let group = if k < 6 { "Cards for the next bullet" } else { "Cards for every bullet" };
            let mut r = ShopRow::new(group, ShopArea::Cards, Icon::Wide, name);
            (r.ready, r.state, r.cost) = (true, "free".into(), k as u32 % 3);
            rows.push(r);
        }
        for k in 0..bag + 2 {
            let mut r = ShopRow::new(BAG, ShopArea::Cards, Icon::Gas, &format!("Buckshot gas {k}"));
            (r.ready, r.on, r.state, r.cost) = (true, k < 2, if k < 2 { format!("slot {}", k + 1) } else { "in the bag".into() }, 2);
            rows.push(r);
        }
        for name in ["New rolls", "Deeper rolls", "Shallower rolls", "Empty the gun", "Empty the bag"] {
            let mut r = ShopRow::new("", ShopArea::Upgrades, Icon::Fast, name);
            (r.ready, r.about) = (true, "Roll the shelf's bullets and the rack's guns again.".into());
            rows.push(r);
        }
        let lines = vec!["Everything is free. Put cards in the gun: the squad fires them left to right, over and over.".into(), "Guns and bullets are rolled as on planet 3; the buttons along the bottom roll them again, deeper or shallower".into()];
        Shop { heading: "The gun range".into(), lines, purse: "Free".into(), rows, slots: 6, budget: (4, 10), range: true, from_shop: false, to_range: false, turrets: false, bench: String::new(), field: false, glance: None, pane: None, dps: None, turret_base: None, stats: Vec::new(), run: None, slime: None, beat: None, pin: None, pick_one: false, twist: None, shots: Vec::new(), plain_shot: None, loadouts: Vec::new(), new_loadout: None, was: None, test: None, test_was: None, trial: None }
    }

    /// Shop B (owner's pick, 11-15 19:37Z): a click picks a row and the
    /// pane tells it; its button or Enter buys it. The tabs open by a
    /// click, Tab and their number; Land acts at once and Give up on a
    /// second click; Esc goes back to the main page, on Run.
    #[test]
    fn the_shops_rows_pick_and_buy() {
        let mut m = menu();
        m.shop = Some(shop(8));
        m.show(Page::Shop);
        let mut c = Canvas::new((1280, 800));
        let names = |m: &StartMenu| m.shop_tabs().into_iter().map(|t| t.name).collect::<Vec<_>>();
        assert_eq!(names(&m), ["Cards", "Guns", "Squad", "Buildings", "Tools"]);
        // A card on offer (rows 27-30): a click picks it, the pane's button
        // buys it, and so does Enter.
        assert!(click(&mut m, &mut c, Hit::Buy(27)).is_empty(), "a click picks");
        assert!(m.picked && m.rows()[m.focus] == Hit::Buy(27));
        assert_eq!(click(&mut m, &mut c, Hit::Do(27)), vec![StartEvent::Buy(27)], "the pane's button buys");
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Buy(27)], "so does Enter");
        // The upgrades on their tabs.
        assert!(click(&mut m, &mut c, Hit::ShopTab(3)).is_empty());
        assert_eq!(names(&m)[m.shop_tab], "Buildings");
        c.clear();
        m.draw(&mut c);
        assert!(m.rect_of(Hit::Buy(0)).is_none() && m.rect_of(Hit::Buy(27)).is_none(), "the other tabs' rows are put away");
        assert!(m.rect_of(Hit::Buy(23)).is_some() && m.rect_of(Hit::Buy(26)).is_some(), "the gun and the bag stay");
        assert!(click(&mut m, &mut c, Hit::Buy(8)).is_empty());
        assert_eq!(click(&mut m, &mut c, Hit::Do(8)), vec![StartEvent::Buy(8)]);
        // Tab goes round; a number picks a tab, nothing picked on it.
        m.key(KeyCode::Tab, true);
        assert_eq!(names(&m)[m.shop_tab], "Tools");
        m.key(KeyCode::Digit2, true);
        assert_eq!((names(&m)[m.shop_tab].as_str(), m.picked), ("Guns", false));
        // The keyboard's first key picks the tab's first row (the carried
        // gun heads the table) rather than buying it unseen.
        assert!(m.key(KeyCode::Enter, true).is_empty(), "the first Enter picks");
        assert_eq!((m.rows()[m.focus], m.picked), (Hit::Buy(20), true));
        m.key(KeyCode::ArrowRight, true);
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Buy(21)]);
        // The carried gun's button does nothing; a gun card's takes it out.
        assert!(click(&mut m, &mut c, Hit::Buy(20)).is_empty());
        assert!(m.rect_of(Hit::Do(20)).is_none(), "the carried gun has no button");
        assert!(click(&mut m, &mut c, Hit::Buy(23)).is_empty());
        assert_eq!(StartMenu::button_of(&m.shop.as_ref().unwrap().rows[23]), ("Take it out of the gun".to_string(), true));
        assert_eq!(click(&mut m, &mut c, Hit::Do(23)), vec![StartEvent::Buy(23)]);
        assert_eq!(click(&mut m, &mut c, Hit::Next), vec![StartEvent::NextLevel]);
        // Giving up takes a second click (the store review, 12-16), and
        // any other click between lets it go; the button keeps its place.
        let at = m.rect_of(Hit::EndRun);
        assert!(click(&mut m, &mut c, Hit::EndRun).is_empty(), "the first click arms Give up");
        assert_eq!(m.rect_of(Hit::EndRun), at, "armed, it stays where it was");
        assert!(click(&mut m, &mut c, Hit::ShopTab(0)).is_empty());
        assert!(click(&mut m, &mut c, Hit::EndRun).is_empty(), "a click between lets it go");
        assert_eq!(click(&mut m, &mut c, Hit::EndRun), vec![StartEvent::EndRun]);
        // A refused buy's notice shows in the shop and goes with it.
        m.notice = Some("Scorch: not enough points, or locked".into());
        m.key(KeyCode::Escape, true);
        assert_eq!((m.page, m.rows()[m.focus], m.notice.as_deref()), (Page::Main, Hit::Run, None));
    }

    /// An offer bought keeps its place for the rest of the visit (the store
    /// review, 2026-12-16; the owner: "I don't like when the tiles change
    /// after you buy and the number of tiles decreases"): the others stay
    /// where they were, at their size, the bought one's place says so and
    /// is no button; a reroll's fresh offers fill the places; a tab bought
    /// empty stays; the armory keeps none; the next planet's shop starts
    /// afresh.
    /// Tabs by what you buy (the store review's mock-up 5, 12-16): the
    /// Owned tab is last and off the tab row, opened from a button at the
    /// loadouts' row's end, which shuts it again; an upgrade tab whose
    /// rows have parts lays out a column a part, in Fight, Survive, Earn
    /// order, where the columns fit.
    #[test]
    fn the_shop_keeps_owned_in_a_drawer_and_upgrades_in_parts() {
        let mut m = menu();
        let mut sh = with_loadouts(shop(8), 2);
        for (k, part) in ["Earn", "Fight", "Survive", "Fight", "Earn", "Survive", "Survive", "Fight"].into_iter().enumerate() {
            sh.rows[k].part = part.into();
        }
        let mut gun = ShopRow::new(OWNED, ShopArea::Guns, Icon::Scattergun, "Scattergun");
        gun.on = true;
        sh.rows.push(gun);
        m.shop = Some(sh);
        m.show(Page::Shop);
        let tabs = m.shop_tabs();
        let names: Vec<&str> = tabs.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names.last(), Some(&OWNED), "{names:?}");
        let up = tabs.iter().find(|t| t.name == "Squad").unwrap();
        assert_eq!(up.rows, [1, 3, 7, 2, 5, 6, 0, 4], "Fight, Survive, Earn, each in order");
        let mut c = Canvas::new((1920, 1080));
        m.draw(&mut c);
        let owned_k = tabs.len() - 1;
        let button = m.rect_of(Hit::ShopTab(owned_k)).expect("the drawer's button");
        let tab_row = m.rect_of(Hit::ShopTab(0)).unwrap();
        assert!(button.bottom() < tab_row.y, "on the loadouts' row, over the tabs");
        assert!(m.hits.iter().filter(|(_, h)| *h == Hit::ShopTab(owned_k)).count() == 1, "not on the tab row too");
        click(&mut m, &mut c, Hit::ShopTab(owned_k));
        assert_eq!(m.shop_tab, owned_k);
        click(&mut m, &mut c, Hit::ShopTab(owned_k));
        assert_eq!(m.shop_tab, 0, "again shuts it");
        // The upgrades in three columns at 1920 x 1080: Fight's rows over
        // each other at the left, Survive's beside them.
        assert!(m.open_shop_tab_named("Squad"));
        c.clear();
        m.draw(&mut c);
        let at = |i: usize| m.rect_of(Hit::Buy(i)).unwrap();
        assert_eq!(at(1).x, at(3).x);
        assert!(at(3).y > at(1).y && at(7).y > at(3).y);
        assert!(at(2).x > at(1).x && at(0).x > at(2).x);
        assert_eq!(at(1).y, at(2).y);
    }

    /// Cards on trial (the store review, 12-16): a pill after the tabs
    /// says how many, whichever tab is open, and a click on it opens the
    /// tab holding the last one and picks it, so Buy all and Put back are
    /// up.
    #[test]
    fn the_shops_trial_pill_finds_the_cards_on_trial() {
        let mut m = menu();
        let mut sh = shop(8);
        // "Cards 5" (row 28) on the shelf and its copy in the gun.
        sh.rows[28].trying = true;
        sh.rows[24].trying = true;
        sh.trial = Some(TrialBuy { count: 1, price: "105".into(), ready: true });
        m.shop = Some(sh);
        m.show(Page::Shop);
        assert!(m.open_shop_tab_named("Guns"));
        let mut c = Canvas::new((1920, 1080));
        m.draw(&mut c);
        let pill = m.rect_of(Hit::Trying).expect("the pill on the Guns tab");
        m.moved(Some((pill.x + pill.w / 2.0, pill.y + pill.h / 2.0)));
        m.button(Button::Left, true);
        m.button(Button::Left, false);
        assert_eq!(m.shop_tabs()[m.shop_tab].name, "Cards");
        assert_eq!(m.picked_row(), Some(28));
        // None on trial: no pill.
        m.shop.as_mut().unwrap().trial = None;
        c.clear();
        m.draw(&mut c);
        assert!(m.rect_of(Hit::Trying).is_none());
    }

    /// The compare tab (the store review's mock-up 3, 12-16): a right
    /// click on a card, gun or turret puts it in, three at most (a fourth
    /// takes the first's place) and a second takes it out; C does the same
    /// on the keyboard's row. The tab draws yours and each offer, each head
    /// a button that picks it; when its last goes, the counter turns back
    /// to the first tab; another shop starts with none.
    #[test]
    fn the_shop_compares_up_to_three_offers_beside_yours() {
        let mut m = menu();
        m.shop = Some(shop(8));
        m.show(Page::Shop);
        let mut c = Canvas::new((1920, 1080));
        m.draw(&mut c);
        let right = |m: &mut StartMenu, c: &mut Canvas, i: usize| {
            let r = m.rect_of(Hit::Buy(i)).unwrap_or_else(|| panic!("row {i} not drawn on tab {}", m.shop_tab));
            m.moved(Some((r.x + r.w / 2.0, r.y + r.h / 2.0)));
            assert!(m.button(Button::Right, true).is_empty());
            c.clear();
            m.draw(c);
        };
        let compare_tab = |m: &StartMenu| m.shop_tabs().into_iter().find(|t| t.kind == shop::TabKind::Compare).map(|t| t.rows);
        assert_eq!(compare_tab(&m), None, "no tab until something is in it");
        // Two cards ("Cards 4", "Cards 5"), then a gun ("Guns 1").
        right(&mut m, &mut c, 27);
        right(&mut m, &mut c, 28);
        assert_eq!(m.page, Page::Shop, "a right click on an offer doesn't go back");
        assert_eq!(compare_tab(&m), Some(vec![27, 28]));
        assert!(m.open_shop_tab_named("Guns"));
        c.clear();
        m.draw(&mut c);
        right(&mut m, &mut c, 21);
        assert_eq!(compare_tab(&m), Some(vec![27, 28, 21]));
        // The gun in use is yours already: not put in.
        m.moved(m.rect_of(Hit::Buy(20)).map(|r| (r.x + r.w / 2.0, r.y + r.h / 2.0)));
        m.button(Button::Right, true);
        assert_eq!(compare_tab(&m), Some(vec![27, 28, 21]));
        // A fourth takes the first's place.
        assert!(m.open_shop_tab_named("Cards"));
        c.clear();
        m.draw(&mut c);
        right(&mut m, &mut c, 29);
        assert_eq!(compare_tab(&m), Some(vec![28, 21, 29]));
        // The tab: a head for each, which picks it.
        assert!(m.open_shop_tab_named(COMPARE));
        c.clear();
        m.draw(&mut c);
        for i in [28, 21, 29] {
            assert!(m.rect_of(Hit::Buy(i)).is_some(), "head {i}");
        }
        // C on the keyboard's row takes it out; a right click on a head too.
        m.pick_row(Hit::Buy(28));
        m.key(KeyCode::KeyC, true);
        assert_eq!(compare_tab(&m), Some(vec![21, 29]));
        c.clear();
        m.draw(&mut c);
        right(&mut m, &mut c, 21);
        right(&mut m, &mut c, 29);
        assert_eq!(compare_tab(&m), None);
        assert_eq!(m.shop_tab, 0, "the first tab, not past the end");
        // Another shop (a new heading) starts with none.
        right(&mut m, &mut c, 27);
        assert_eq!(compare_tab(&m), Some(vec![27]));
        let mut sh = shop(8);
        sh.heading = "Planet 3 next".into();
        m.shop = Some(sh);
        c.clear();
        m.draw(&mut c);
        assert_eq!(compare_tab(&m), None);
    }

    #[test]
    fn the_shops_offers_keep_their_places_when_bought() {
        let mut m = menu();
        m.shop = Some(shop(8));
        m.show(Page::Shop);
        let mut c = Canvas::new((1920, 1080));
        m.draw(&mut c);
        // The four offers are rows 27-30 ("Cards 4" to "Cards 7").
        let before: Vec<Rect> = (27..31).map(|i| m.rect_of(Hit::Buy(i)).expect("drawn")).collect();
        let bought = |m: &mut StartMenu, c: &mut Canvas, gone: &[&str], heading: &str| {
            let mut sh = shop(8);
            sh.rows.retain(|r| !gone.contains(&r.name.as_str()));
            sh.heading = heading.into();
            m.shop = Some(sh);
            c.clear();
            m.draw(c);
            m.shop_tabs()
        };
        let tabs = bought(&mut m, &mut c, &["Cards 5"], "Planet 2 next");
        assert_eq!(tabs[0].places.len(), 4, "four places still");
        assert!(matches!(&tabs[0].places[1], shop::Spot::Sold(x) if x.name == "Cards 5"), "{:?}", tabs[0].places);
        assert_eq!(tabs[0].rows, [27, 28, 29], "the keyboard walks the offers left");
        let after: Vec<Option<Rect>> = (27..30).map(|i| m.rect_of(Hit::Buy(i))).collect();
        assert_eq!(after, [Some(before[0]), Some(before[2]), Some(before[3])], "the others stay put, at their size");
        let gap = before[1];
        assert!(!m.hits.iter().any(|(r, h)| matches!(h, Hit::Buy(_)) && r.contains((gap.x + gap.w / 2.0, gap.y + gap.h / 2.0))), "the bought place is no button");
        // Two more bought: still four places.
        let tabs = bought(&mut m, &mut c, &["Cards 5", "Cards 4", "Cards 7"], "Planet 2 next");
        assert_eq!((tabs[0].places.len(), tabs[0].rows.len()), (4, 1));
        assert_eq!(m.rect_of(Hit::Buy(27)), Some(before[2]), "Cards 6 where it stood");
        // All bought: the tab stays, every place sold.
        let tabs = bought(&mut m, &mut c, &["Cards 4", "Cards 5", "Cards 6", "Cards 7"], "Planet 2 next");
        assert_eq!((tabs[0].name.as_str(), tabs[0].places.len(), tabs[0].rows.len()), ("Cards", 4, 0));
        // A reroll: fresh offers fill the places, none sold.
        let mut sh = shop(8);
        for r in sh.rows.iter_mut().filter(|r| r.group == "Cards") {
            r.name = r.name.replace("Cards", "Fresh");
        }
        m.shop = Some(sh);
        c.clear();
        m.draw(&mut c);
        let tabs = m.shop_tabs();
        assert_eq!(tabs[0].places, (27..31).map(shop::Spot::Row).collect::<Vec<_>>());
        // The next planet's shop starts afresh: three offers, three places.
        let tabs = bought(&mut m, &mut c, &["Cards 5"], "Planet 3 next");
        assert_eq!(tabs[0].places, (27..30).map(shop::Spot::Row).collect::<Vec<_>>());
        // One more bought there; the gun range's armory keeps no places,
        // and a trip there and back keeps the shop's.
        let sold = |t: &shop::ShopTab| t.places.iter().map(|p| matches!(p, shop::Spot::Sold(_))).collect::<Vec<_>>();
        let tabs = bought(&mut m, &mut c, &["Cards 5", "Cards 6"], "Planet 3 next");
        assert_eq!(sold(&tabs[0]), [false, true, false]);
        m.shop = Some(armory(3));
        c.clear();
        m.draw(&mut c);
        assert!(m.shop_tabs().iter().all(|t| !sold(t).contains(&true)));
        let tabs = bought(&mut m, &mut c, &["Cards 5", "Cards 6"], "Planet 3 next");
        assert_eq!(sold(&tabs[0]), [false, true, false], "back from the range, the same places");
    }

    /// The shop stays put when a card goes into the bag or comes out of
    /// it (owner, 11-15 02:58Z): the gun's slots, the bag, the tabs and
    /// the buttons keep their places at every screen and UI size.
    #[test]
    fn the_shop_holds_still_when_the_bag_fills() {
        let place = |bag: bool, screen: (u32, u32), user: f32| {
            let mut sh = shop(6);
            for r in sh.rows.iter_mut().filter(|r| r.area == ShopArea::Cards && !r.on) {
                r.group = if bag && r.name.ends_with('3') { BAG } else { "Cards" }.into();
            }
            let mut m = menu();
            m.shop = Some(sh);
            m.show(Page::Shop);
            let mut c = Canvas::new(screen);
            c.ui.user = user;
            m.draw(&mut c);
            let mut at: Vec<(Hit, Rect)> = m.hits.iter().filter(|(_, h)| matches!(h, Hit::Slot(_) | Hit::ShopTab(_) | Hit::Next | Hit::EndRun)).map(|&(r, h)| (h, r)).collect();
            at.extend(m.slot_rects.iter().map(|&r| (Hit::Next, r)));
            at.extend(m.bag.map(|r| (Hit::EndRun, r)));
            at
        };
        for screen in [(1280, 720), (1600, 900), (1920, 1080)] {
            for user in crate::world::settings::STEPS {
                assert_eq!(place(false, screen, user), place(true, screen, user), "{screen:?} at {user}: the shop moved when a card went into the bag");
            }
        }
    }

    /// The gun range's armory is the shop page with its own buttons: Back
    /// to the range goes on to the round (`NextLevel`), and so do Esc and
    /// a right click; Leave the range is `EndRun`; its tools act at once.
    /// The main page's Gun range row opens it.
    #[test]
    fn the_gun_ranges_armory_goes_back_to_the_range() {
        let mut m = menu();
        let mut c = Canvas::new((1280, 800));
        assert_eq!(click(&mut m, &mut c, Hit::Range), vec![StartEvent::Range]);
        assert!(m.rows().iter().position(|&h| h == Hit::Range) < m.rows().iter().position(|&h| h == Hit::Options), "before Options");
        m.shop = Some(armory(3));
        m.show(Page::Shop);
        let names: Vec<String> = m.shop_tabs().into_iter().map(|t| t.name).collect();
        assert_eq!(names, ["Guns", "Bullets", "Cards for the next bullet", "Cards for every bullet"]);
        let tool = m.shop.as_ref().unwrap().rows.iter().position(|r| r.name == "Deeper rolls").unwrap();
        assert_eq!(click(&mut m, &mut c, Hit::Do(tool)), vec![StartEvent::Buy(tool)], "a tool acts at once");
        assert_eq!(click(&mut m, &mut c, Hit::Next), vec![StartEvent::NextLevel]);
        assert_eq!(click(&mut m, &mut c, Hit::EndRun), vec![StartEvent::EndRun]);
        assert_eq!(m.key(KeyCode::Escape, true), vec![StartEvent::NextLevel]);
        assert_eq!(m.button(Button::Right, true), vec![StartEvent::NextLevel]);
        // The bullets lie on their grid: a shape's row, a payload's column.
        m.open_shop_tab(1);
        c.clear();
        m.draw(&mut c);
        let at = |m: &StartMenu, name: &str| m.rect_of(Hit::Buy(m.shop.as_ref().unwrap().rows.iter().position(|r| r.name == name).unwrap())).unwrap();
        let (a, b, d) = (at(&m, "Standard bullet"), at(&m, "Standard germ"), at(&m, "Buckshot bullet"));
        assert!((a.y - b.y).abs() < 0.5 && b.x > a.x && (a.x - d.x).abs() < 0.5 && d.y > a.y, "a row a shape, a column a payload");
        // The run's shop goes back to the main page, on Run.
        m.shop.as_mut().unwrap().range = false;
        assert!(m.key(KeyCode::Escape, true).is_empty());
        assert_eq!((m.page, m.rows()[m.focus]), (Page::Main, Hit::Run));
    }

    /// Drags `from` to `to` (both as last drawn): press, move past
    /// `DRAG_FROM`, move on, let go.
    fn drag(m: &mut StartMenu, c: &mut Canvas, from: Hit, to: (f32, f32)) -> Vec<StartEvent> {
        c.clear();
        m.draw(c);
        let r = m.rect_of(from).unwrap_or_else(|| panic!("{from:?} not drawn"));
        let a = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        m.moved(Some(a));
        assert!(m.button(Button::Left, true).is_empty());
        m.moved(Some((a.0 + 10.0, a.1 + 10.0)));
        m.moved(Some(to));
        // Drawn mid-drag: the card rides under the pointer, nothing panics.
        c.clear();
        m.draw(c);
        m.button(Button::Left, false)
    }

    fn centre(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// A card dragged from the counter onto any slot of a six-slot gun, at
    /// 200% on a small screen, lands in that slot by its own number (the
    /// 11-15 review: when the shop scrolled, a drop could land in the wrong
    /// slot); one let go on the top bar does nothing.
    #[test]
    fn a_drop_lands_in_its_own_slot() {
        let mut m = menu();
        let mut sh = shop(14);
        sh.slots = 6;
        m.shop = Some(sh);
        m.show(Page::Shop);
        let mut c = Canvas::new((1280, 720));
        c.ui.user = 2.0;
        c.clear();
        m.draw(&mut c);
        assert!(!m.scrolls());
        let card = 30;
        assert!(m.rect_of(Hit::Buy(card)).is_some(), "a card on the counter");
        for k in 0..6 {
            let to = centre(m.slot_rects[k]);
            assert_eq!(drag(&mut m, &mut c, Hit::Buy(card), to), vec![StartEvent::Move(card, k)], "slot {k}");
        }
        assert!(drag(&mut m, &mut c, Hit::Buy(card), (300.0, 10.0)).is_empty(), "the top bar takes no drop");
    }

    /// The owner, 20:32Z: "When I buy a card it goes into the gun but I
    /// don't see how to move cards around." A card dragged onto a slot
    /// moves there (a bag card or one on offer goes in at that slot), onto
    /// the bag comes out, onto its own slot or nowhere does nothing; a
    /// short wobble is still a click, which picks it; Q and E move the
    /// focused card a slot and the focus follows.
    #[test]
    fn cards_drag_to_slots_and_q_and_e_move_them() {
        let mut m = menu();
        m.shop = Some(shop(8));
        m.show(Page::Shop);
        let mut c = Canvas::new((1600, 900));
        c.clear();
        m.draw(&mut c);
        // Rows 23-25 are in the gun (slots 1-3), slot 4 is empty, 26 in the
        // bag, 27-30 on offer.
        let (first, gun3) = (23, 25);
        assert_eq!((m.slot_of(gun3), m.slot_of(26)), ((Some(2), 3), (None, 3)));
        let slot: Vec<(f32, f32)> = m.slot_rects.iter().map(|&r| centre(r)).collect();
        assert_eq!(slot.len(), 4);
        assert_eq!(drag(&mut m, &mut c, Hit::Buy(first), slot[2]), vec![StartEvent::Move(first, 2)], "first to third");
        assert_eq!(drag(&mut m, &mut c, Hit::Buy(gun3), slot[0]), vec![StartEvent::Move(gun3, 0)], "third to first");
        assert!(drag(&mut m, &mut c, Hit::Buy(gun3), slot[2]).is_empty(), "its own slot");
        assert!(m.rect_of(Hit::Slot(3)).is_some(), "the empty slot is a target");
        assert_eq!(drag(&mut m, &mut c, Hit::Buy(26), slot[3]), vec![StartEvent::Move(26, 3)], "a bag card into the empty slot");
        assert_eq!(drag(&mut m, &mut c, Hit::Buy(27), slot[1]), vec![StartEvent::Move(27, 1)], "one on offer, bought into a slot");
        let bag = m.bag.unwrap();
        assert_eq!(drag(&mut m, &mut c, Hit::Buy(first), (bag.right() - 4.0, bag.y + 4.0)), vec![StartEvent::Buy(first)], "onto the bag: out");
        assert!(drag(&mut m, &mut c, Hit::Buy(26), centre(bag)).is_empty(), "a bag card onto the bag");
        // Since 12-11 a gun card let go anywhere off the gun comes out
        // (the owner: "it should be easy to take test cards/bullet out of
        // you gun"); a near miss between two slots does nothing.
        assert_eq!(drag(&mut m, &mut c, Hit::Buy(first), (5.0, 5.0)), vec![StartEvent::Buy(first)], "let go off the gun: out");
        let between = ((m.slot_rects[0].right() + m.slot_rects[1].x) / 2.0, centre(m.slot_rects[0]).1);
        assert!(drag(&mut m, &mut c, Hit::Buy(first), between).is_empty(), "between two slots");
        m.open_shop_tab(1);
        assert!(drag(&mut m, &mut c, Hit::Buy(21), slot[0]).is_empty(), "guns do not drag");
        // A wobble under `DRAG_FROM` is a click: it picks the card.
        let r = m.rect_of(Hit::Buy(first)).unwrap();
        m.moved(Some(centre(r)));
        m.button(Button::Left, true);
        m.moved(Some((centre(r).0 + 3.0, centre(r).1)));
        assert!(m.button(Button::Left, false).is_empty());
        assert!(m.picked && m.rows()[m.focus] == Hit::Buy(first));
        // Q and E: the focus is on the second card in the gun.
        m.focus = m.rows().iter().position(|&h| h == Hit::Buy(first + 1)).unwrap();
        let at = m.focus;
        assert_eq!(m.key(KeyCode::KeyQ, true), vec![StartEvent::Move(first + 1, 0)]);
        assert_eq!(m.focus, at - 1, "the focus goes with the card");
        m.focus = at;
        assert_eq!(m.key(KeyCode::KeyE, true), vec![StartEvent::Move(first + 1, 2)]);
        assert_eq!(m.focus, at + 1);
        m.focus = at - 1;
        assert!(m.key(KeyCode::KeyQ, true).is_empty(), "the first slot can't go sooner");
        m.focus = at + 1;
        assert!(m.key(KeyCode::KeyE, true).is_empty(), "the last can't go later");
        m.focus = m.rows().iter().position(|&h| h == Hit::Buy(26)).unwrap();
        assert!(m.key(KeyCode::KeyE, true).is_empty(), "a bag card has no slot");
    }

    /// The main page with every row (Run, Random planet, Edit maps, What
    /// is new: nine)
    /// stays on screen at every size and UI scale, with the game's eleven
    /// options (whose page sets the scale for every page).
    #[test]
    fn the_full_main_page_fits() {
        for screen in [(1280, 720), (1600, 900), (1920, 1080)] {
            for user in crate::world::settings::STEPS {
                let mut m = menu();
                while m.options.len() < 11 {
                    let k = format!("o{}", m.options.len());
                    m.options.push(Opt::new(&k, &k, &["0", "1"], "0", "0", ""));
                }
                (m.planets, m.edit_maps, m.run_live) = (true, true, true);
                // (Nine with "What is new", 11-18: the rows shrink to fit.)
                m.build = Some(build_page(6, 2));
                let mut c = Canvas::new(screen);
                c.ui.user = user;
                // (Scrolled to each since 11-15: a big UI size scrolls.)
                for h in m.rows() {
                    shown(&mut m, &mut c, h);
                    let r = m.rect_of(h).unwrap_or_else(|| panic!("{h:?} not drawn"));
                    assert!(r.bottom() <= screen.1 as f32 - 30.0, "{screen:?} at {user}: {h:?} {r:?} reaches the hint line");
                }
            }
        }
    }

    /// "Random planet" (the roguelike's planets, 2026-11-14) shows only
    /// when the game makes planets, after the campaign, and the keyboard
    /// walks to it in the order drawn.
    #[test]
    fn random_planet_shows_only_when_the_game_makes_planets() {
        let mut m = menu();
        let mut c = Canvas::new((1280, 800));
        m.draw(&mut c);
        assert!(m.rect_of(Hit::RandomPlanet).is_none());
        m.planets = true;
        assert_eq!(click(&mut m, &mut c, Hit::RandomPlanet), vec![StartEvent::RandomPlanet]);
        assert_eq!(m.rows()[4], Hit::RandomPlanet, "after Run, Endless, Sandbox and Campaign");
        let y = |m: &StartMenu, h: Hit| m.rect_of(h).unwrap().y;
        assert!(y(&m, Hit::Campaign) < y(&m, Hit::RandomPlanet) && y(&m, Hit::RandomPlanet) < y(&m, Hit::Options));
        m.focus = 0;
        for _ in 0..4 {
            m.key(KeyCode::ArrowDown, true);
        }
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::RandomPlanet]);
    }

    #[test]
    fn edit_maps_shows_only_when_the_game_has_an_editor() {
        let mut m = menu();
        let mut c = Canvas::new((1280, 800));
        m.draw(&mut c);
        assert!(m.rect_of(Hit::EditMaps).is_none());
        m.edit_maps = true;
        assert_eq!(click(&mut m, &mut c, Hit::EditMaps), vec![StartEvent::EditMaps]);
        // Quit is still last, and Esc from the key card lands on Options
        // (whose last tab it is; the main page has no Keys row since 11-15).
        m.key(KeyCode::ArrowUp, true);
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Quit]);
        m.show(Page::Keys);
        m.key(KeyCode::Escape, true);
        assert_eq!(m.rows()[m.focus], Hit::Options);
    }

    #[test]
    fn options_turn_and_go_back_to_their_defaults() {
        let mut m = menu();
        m.show(Page::Options);
        m.key(KeyCode::ArrowDown, true);
        m.key(KeyCode::ArrowLeft, true);
        assert_eq!(m.changed("panic"), Some("1"));
        assert_eq!(m.changed("own"), None);
        m.key(KeyCode::Backspace, true);
        assert_eq!(m.page, Page::Options, "Backspace on the options page resets, not back");
        assert_eq!(m.changed("panic"), None);
        let mut c = Canvas::new((1280, 800));
        click(&mut m, &mut c, Hit::Turn(0, 1));
        assert_eq!(m.changed("own"), Some("on"));
        click(&mut m, &mut c, Hit::Turn(1, -1));
        click(&mut m, &mut c, Hit::ResetAll);
        assert!(m.options.iter().all(|o| o.is_default()));
        click(&mut m, &mut c, Hit::Turn(1, 1));
        click(&mut m, &mut c, Hit::Reset(1));
        assert!(!m.option("panic").unwrap().is_default(), "a click on the row only takes the focus");
        assert_eq!(m.rows()[m.focus], Hit::Reset(1));
        click(&mut m, &mut c, Hit::Default(1));
        assert!(m.option("panic").unwrap().is_default(), "its \"back to\" line resets it");
        c.clear();
        m.draw(&mut c);
        assert!(m.rect_of(Hit::Default(1)).is_none(), "and goes once it is the default");
    }

    /// The UI size is a display choice: All to defaults leaves it, and the
    /// sandbox's line does not list it as a rule (the review, 11-15).
    #[test]
    fn all_to_defaults_keeps_the_ui_size() {
        let mut m = menu();
        m.options.push(Opt::new("ui", "UI and text size", &["100%", "150%", "200%"], "100%", "200%", ""));
        // The volume too (sound pass two, 2026-11-20).
        m.options.push(Opt::new("volume", "Volume", &["50%", "100%"], "100%", "50%", ""));
        let mut c = Canvas::new((1280, 800));
        m.show(Page::Options);
        click(&mut m, &mut c, Hit::Turn(1, 1));
        click(&mut m, &mut c, Hit::ResetAll);
        assert_eq!(m.changed("ui"), Some("200%"));
        assert_eq!(m.changed("volume"), Some("50%"));
        assert_eq!(m.changed("panic"), None);
    }

    #[test]
    fn f1_and_question_mark_open_the_key_card_from_any_page_and_go_back() {
        let mut m = menu();
        m.show(Page::Options);
        m.key(KeyCode::F1, true);
        assert_eq!(m.page, Page::Keys);
        m.key(KeyCode::Slash, true);
        assert_eq!(m.page, Page::Options);
        m.key(KeyCode::Slash, true);
        m.key(KeyCode::Escape, true);
        assert_eq!(m.page, Page::Options);
    }

    /// At every UI size the options page's last row and its buttons stay
    /// on the screen (they ran off at 150% on 900 lines before the cap),
    /// a tab of more than fit paged, not scrolled.
    #[test]
    fn every_ui_size_reaches_every_option() {
        for screen in [(1280, 800), (1600, 900), (1920, 1080)] {
            for user in crate::world::settings::STEPS {
                let mut m = menu();
                // As many options as the game has, and more.
                for k in 0..20 {
                    m.options.push(Opt::new(&format!("o{k}"), "An option", &["0", "1"], "0", "0", "What it does"));
                }
                m.show(Page::Options);
                let mut c = Canvas::new(screen);
                c.ui.user = user;
                let last = m.options.len() - 1;
                for h in [Hit::Reset(0), Hit::Reset(last), Hit::Back, Hit::ResetAll] {
                    shown(&mut m, &mut c, h);
                    let r = m.rect_of(h).unwrap();
                    // (Back is in the header, over the body.)
                    assert!(h == Hit::Back || (r.y >= m.body.unwrap().y && r.bottom() <= m.body.unwrap().bottom() + 0.5), "{screen:?} at {user}: {h:?} {r:?} not in view");
                    assert_eq!(m.scroll_max, 0.0, "{screen:?} at {user}: the options page scrolls");
                    assert!(r.bottom() <= screen.1 as f32 && r.right() <= screen.0 as f32, "{screen:?} at {user}: {h:?} {r:?}");
                }
            }
        }
    }

    /// The owner, 11-14 20:23Z: "changing the UI zoom, doesn't change the
    /// main menu". The main page grows with the UI size and stays on screen.
    #[test]
    fn the_main_page_follows_the_ui_size() {
        for screen in [(1280, 800), (1600, 900), (1920, 1080), (2560, 1440)] {
            let size = |user: f32| {
                let mut m = menu();
                let mut c = Canvas::new(screen);
                c.ui.user = user;
                shown(&mut m, &mut c, Hit::Quit);
                let r = m.rect_of(Hit::Quit).unwrap();
                assert!(r.bottom() <= screen.1 as f32 && r.right() <= screen.0 as f32, "{screen:?} at {user}: {r:?}");
                m.scroll = 0.0;
                c.clear();
                m.draw(&mut c);
                m.rect_of(Hit::Sandbox).unwrap().h
            };
            assert!(size(1.5) > size(1.0) * 1.2, "{screen:?}: 150% grows the main page");
            assert!(size(0.75) < size(1.0), "{screen:?}: 75% shrinks it");
        }
    }

    #[test]
    fn clicks_pick_rounds_at_every_size() {
        for screen in [(640, 400), (1280, 800), (1920, 1080), (3840, 2160)] {
            let mut m = menu();
            let mut c = Canvas::new(screen);
            assert_eq!(click(&mut m, &mut c, Hit::Sandbox), vec![StartEvent::Sandbox], "{screen:?}");
            click(&mut m, &mut c, Hit::Campaign);
            assert_eq!(click(&mut m, &mut c, Hit::Mission(2)), vec![StartEvent::Mission(2)], "{screen:?}");
            click(&mut m, &mut c, Hit::Back);
            m.key(KeyCode::F1, true);
            assert_eq!(m.page, Page::Keys);
            click(&mut m, &mut c, Hit::Back);
            assert_eq!(click(&mut m, &mut c, Hit::Quit), vec![StartEvent::Quit]);
            // A press on one button and a release on another is no click.
            m.scroll = 0.0;
            c.clear();
            m.draw(&mut c);
            let a = m.rect_of(Hit::Sandbox).unwrap();
            let q = m.rect_of(Hit::Run).unwrap();
            m.moved(Some((a.x + 4.0, a.y + 4.0)));
            m.button(Button::Left, true);
            m.moved(Some((q.x + 4.0, q.y + 4.0)));
            assert!(m.button(Button::Left, false).is_empty());
        }
    }

    /// The owner, 11-15 07:56Z: "Changing the UI /text percentage increase
    /// does do what it should the menus are unaffected. The gun range is
    /// unaffected (I cannot read any of the text)". Every page is drawn at
    /// the UI size: 200% doubles it (within the cap on the window), and a
    /// page that no longer fits scrolls to every row, the keyboard's too.
    #[test]
    fn every_page_follows_the_ui_size() {
        for screen in [(1280, 800), (1920, 1080), (2560, 1440)] {
            for page in [Page::Main, Page::Missions, Page::Options, Page::Keys, Page::Shop, Page::News, Page::Runs, Page::Met, Page::Notes, Page::Bind] {
                let size = |user: f32| {
                    let mut m = menu();
                    m.build = Some(build_page(12, 4));
                    m.runs = past_runs(30);
                    m.met = met_list();
                    m.notes = notes_list();
                    m.keys = (0..40).map(|k| (format!("K{k}"), "Does a thing".to_string())).collect();
                    m.binds = binds();
                    m.shop = Some(if page == Page::Shop { armory(9) } else { shop(14) });
                    m.show(page);
                    let mut c = Canvas::new(screen);
                    c.ui.user = user;
                    c.clear();
                    m.draw(&mut c);
                    // Every row reachable by the keyboard alone.
                    for _ in 0..m.rows().len() {
                        m.key(KeyCode::ArrowDown, true);
                        c.clear();
                        m.draw(&mut c);
                        c.clear();
                        m.draw(&mut c);
                        let h = m.rows()[m.focus];
                        let r = m.rect_of(h).unwrap_or_else(|| panic!("{screen:?} {page:?} at {user}: {h:?} scrolled away"));
                        // (The shop is one screen of its own, no body.)
                        let b = m.body.unwrap_or(Rect::new(0.0, 0.0, screen.0 as f32, screen.1 as f32));
                        // The shop's two buttons and the inner pages'
                        // header are fixed, over and under the body.
                        let fixed = matches!(h, Hit::Next | Hit::EndRun) || (matches!(page, Page::Options | Page::Keys | Page::Missions | Page::News | Page::Runs | Page::Met | Page::Notes | Page::Bind) && matches!(h, Hit::Back | Hit::Rebind | Hit::ResetKeys | Hit::Replay));
                        assert!(r.y >= 0.0 && r.bottom() <= screen.1 as f32, "{screen:?} {page:?} at {user}: {h:?} {r:?} off the screen");
                        assert!(fixed || (r.y >= b.y - 0.5 && r.bottom() <= b.bottom() + 0.5), "{screen:?} {page:?} at {user}: {h:?} {r:?} not in view of {b:?}");
                    }
                    let probe = match page {
                        // (Land: the bottom bar's, whose height is fixed;
                        // the counter's rows shrink to fit before they page.)
                        Page::Shop | Page::Stars => Hit::Next,
                        Page::Options => Hit::Reset(0),
                        Page::Missions => Hit::Mission(0),
                        Page::News => Hit::Line(0),
                        Page::Runs => Hit::PastRun(0),
                        Page::Met | Page::Notes => Hit::Seen(0),
                        Page::Bind => Hit::Bind(0),
                        Page::Keys | Page::Main => Hit::Back,
                    };
                    let probe = if page == Page::Main { Hit::Sandbox } else { probe };
                    m.scroll = 0.0;
                    shown(&mut m, &mut c, probe);
                    (m.drawn.iter().find(|(_, h)| *h == probe).unwrap().0.h, c.ui.px(screen))
                };
                let (a, pa) = size(1.0);
                let (b, pb) = size(2.0);
                let grew = pb / pa;
                assert!(grew > 1.25, "{screen:?}: 200% is capped to {grew}x");
                assert!(b >= a * grew * 0.9, "{screen:?} {page:?}: 200% drew {b} against {a} at 100% (the size grew {grew}x)");
            }
        }
    }
    /// The Slimes met page's 22 (8 slimes, 8 threats, 6 mini-bosses),
    /// every third not met.
    fn met_list() -> Vec<Met> {
        (0..22)
            .map(|i| Met {
                name: format!("The Slime {i}"),
                kind: "The slime of planet 3".into(),
                group: if i < 8 { 0 } else if i < 16 { 1 } else { 2 },
                words: "It walls its crystals in amber and sets hard where you shoot it. Burn the walls".into(),
                said: "On its landing card".into(),
                still: Some(i as u32),
                met: i % 3 != 2,
                beaten: i as u32,
                won: 1,
                ..Met::default()
            })
            .collect()
    }

    /// Nine field notes (`Page::Notes`), a third found, with long best
    /// lines.
    fn notes_list() -> Vec<Met> {
        (0..9)
            .map(|i| Met {
                name: format!("Combo {i}"),
                kind: "Torch, Blast or Scorch, with Tinder".into(),
                group: 3,
                words: "Fire runs along the brush Tinder lays, so a light at one end walks into the slime, even on ground that hardly burns.".into(),
                said: "First seen in run 12, on planet 2 (The Sprawler)".into(),
                still: (i % 3 == 0).then_some(22 + i as u32),
                met: i % 3 == 0,
                line: Some("best 1,275 · The Sprawler".into()),
                tail: vec!["The Sprawler: 1,275 burned, run 3".into(), "The Grudge: 904 burned, run 12".into(), "The Dozer: 12,630 burned, run 14".into()],
                ..Met::default()
            })
            .collect()
    }

    /// `n` ended runs, each lost a planet further in (to the eighth).
    fn past_runs(n: usize) -> Vec<PastRun> {
        (0..n)
            .map(|k| {
                let depth = (k % 8 + 1) as u32;
                let planets = (1..=8u32)
                    .map(|d| PastPlanet { name: format!("Planet{d}"), slime: "The Trunk".into(), stars: (d < depth).then_some(2), secs: (d <= depth).then_some(600.0 + k as f32) })
                    .collect();
                PastRun { date: format!("2026-11-{:02} 10:00", k % 28 + 1), seed: k as u64, end: "lost".into(), depth, played: 600.0 * depth as f32, planets, why: "The Trunk wiped out the squad at 6:50: 5 to the slime's touch, 1 to fire.".into(), guns: vec!["rifle".into()], cards: vec!["Pierce".into(); 12], bodies: vec!["Grenade".into()], relics: Vec::new() }
            })
            .collect()
    }

    /// The best time on each planet is the fastest won with a star; a
    /// lost planet's and a skipped one's are not times.
    #[test]
    fn best_times_are_wins() {
        let mut runs = past_runs(3);
        runs[0].planets[0].secs = Some(100.0);
        runs[1].planets[0] = PastPlanet { stars: Some(0), secs: Some(5.0), ..runs[1].planets[0].clone() };
        let best = best_times(&runs, 8);
        // Run 0 lost on planet 1 (no stars there): its 100 s is no win.
        assert_eq!(best[0], Some(602.0));
        assert_eq!((best[1], best[2]), (Some(602.0), None));
    }

    /// A build page like the game's: `n` lines of what is new, the first
    /// `fresh` new to this PC, every third as long as the game's longest
    /// (on 11-18 one ran to 310 characters with 150 on how to try it),
    /// and five things to try of two sentences.
    fn build_page(n: usize, fresh: usize) -> BuildPage {
        let long = "Two new bullets, Provoke and Still. Slime near a Provoke hit goes grey after about 5 seconds, lets go of what it holds and charges your guns. Slime near a Still hit is calm for 10 seconds, so a raid drifts past instead of turning on you, and a surge near it does not start until the calm wears off";
        let how = "Buy them in the run's shop from planet 2, or load them in the gun range's armory (Special bullets) and fire at a thick arm of slime and at a raid";
        let news = (0..n)
            .map(|i| NewsLine {
                date: format!("2026-11-{:02}", 18 - (i * 2 / n.max(1)).min(1)),
                lane: "Squad and arsenal".into(),
                sees: if i % 3 == 0 { format!("{i}: {long}") } else { format!("Line {i}: the lime wash on the ground round a firefight is gone") },
                try_it: if i % 2 == 0 { how.into() } else { String::new() },
                new: i < fresh,
            })
            .collect();
        let to_try = (0..5).map(|i| TryLine { text: format!("Thing {i}: drain crystals and buy soldiers from the first second. Does it still win, and what should stop it? Then build two pumps first instead: the slime now raids them about a minute in."), tried: i == 1 }).collect();
        BuildPage { name: "build 3127".into(), long: "build 3127 (d08583d, 2026-11-18)".into(), last: Some("build 3098, 2026-11-17".into()), news, to_try }
    }

    /// A long list of what is new (169 lines on 11-21, eight pages) turns
    /// its pages with the wheel and Left/Right, not only the small pager
    /// in the corner (Milestone 1 test 6, 11-22): a notch down is the next
    /// page, the wheel stops at the ends, and the hint says so.
    /// What is new (Direction 11-24): the things to try over the list,
    /// each day's lines under its heading, new before played, and no
    /// page ending on a heading; the keyboard's line keeps its page.
    #[test]
    fn what_is_new_groups_its_lines_by_day_under_the_things_to_try() {
        assert_eq!(day_name("2026-11-24"), "Tuesday 24 November");
        assert_eq!(day_name("2027-01-01"), "Friday 1 January");
        assert_eq!(day_name("soon"), "soon");
        let said = |c: &Canvas, t: &str| c.runs.iter().any(|r| r.text == t);
        let mut m = menu();
        let mut c = Canvas::new((1280, 800));
        // 40 lines: 0-19 of the 18th, 20-39 of the 17th; 0-24 new.
        m.build = Some(build_page(40, 25));
        let rows = news_rows(&m.build.as_ref().unwrap().news);
        let heads: Vec<&str> = rows.iter().filter_map(|r| if let NewsRow::Day(t, _) = r { Some(t.as_str()) } else { None }).collect();
        assert_eq!(heads, ["Wednesday 18 November  ·  20 new", "Tuesday 17 November  ·  5 new", "Tuesday 17 November  ·  15 played before"]);
        m.show(Page::News);
        m.draw(&mut c);
        assert!(said(&c, "Things to try: 4 of 5 not ticked yet") && said(&c, "Wednesday 18 November  ·  20 new"));
        assert!(m.sheets >= 2);
        // Each page starts on a line or a heading followed by a line, and
        // the keyboard's line keeps its page.
        for p in 0..m.sheets {
            let line = m.try_first[p];
            m.focus = line;
            c.clear();
            m.draw(&mut c);
            assert_eq!(m.sheet, p, "line {line} is on page {p}");
        }
        // A thing to try clicked on this tab ticks it.
        let ev = click(&mut m, &mut c, Hit::Try(0));
        assert_eq!(ev, vec![StartEvent::Tried(0, true)]);
    }

    #[test]
    fn a_long_what_is_new_turns_its_pages_with_the_wheel_and_arrows() {
        let said = |c: &Canvas, t: &str| c.runs.iter().any(|r| r.text == t);
        let mut m = menu();
        let mut c = Canvas::new((1280, 800));
        m.build = Some(build_page(60, 60));
        m.show(Page::News);
        m.draw(&mut c);
        let pages = m.sheets;
        assert!(pages >= 3, "60 lines on one page at 1280 x 800?");
        assert!(said(&c, "Up/Down pick a line  ·  Left/Right or the wheel turn the page  ·  Tab things to try  ·  Esc back"));
        assert_eq!(m.sheet, 0);
        m.wheel(-1);
        c.clear();
        m.draw(&mut c);
        assert_eq!(m.sheet, 1, "a notch down is the next page");
        assert!(said(&c, &format!("2 of {pages}")));
        m.wheel(1);
        m.wheel(1);
        assert_eq!(m.sheet, 0, "the wheel stops at the first page");
        m.wheel(-99);
        assert_eq!(m.sheet, pages - 1, "and at the last");
        m.key(KeyCode::ArrowLeft, true);
        assert_eq!(m.sheet, pages - 2, "Left is the page before");
        m.key(KeyCode::ArrowRight, true);
        assert_eq!(m.sheet, pages - 1);
        // A short list has one page and the hint leaves the paging out.
        m.build = Some(build_page(3, 3));
        m.show(Page::News);
        c.clear();
        m.draw(&mut c);
        assert!(said(&c, "Up/Down pick a line  ·  Tab things to try  ·  Esc back"));
    }

    /// What the build holds (the plan of 2026-11-17: the menu shows the
    /// build, what is new since the last build played, and the things to
    /// try): a row on the main page that counts the new lines, the build
    /// in the corner, and a page of two tabs where the new lines are
    /// marked and a thing to try is ticked by a click or Enter.
    #[test]
    fn the_build_page_marks_what_is_new_and_ticks_what_was_tried() {
        let said = |c: &Canvas, t: &str| c.runs.iter().filter(|r| r.text == t).count();
        let mut m = menu();
        let mut c = Canvas::new((1280, 800));
        m.draw(&mut c);
        assert!(m.rect_of(Hit::Build).is_none() && said(&c, "What is new") == 0, "no row without a build page");
        m.build = Some(build_page(6, 2));
        c.clear();
        m.draw(&mut c);
        assert_eq!(m.rows(), [Hit::Run, Hit::Endless, Hit::Sandbox, Hit::Campaign, Hit::Range, Hit::Viewer, Hit::Build, Hit::Options, Hit::Quit]);
        assert_eq!((said(&c, "2 new"), said(&c, "build 3127 (d08583d, 2026-11-18)"), said(&c, "Experiment on: Shake")), (1, 1, 0));
        // An experiment that is on is named in the corner; two are counted.
        m.options.push(Opt::new("exp:feel", "Shake", &["off", "on"], "off", "on", "").in_tab("Experiments"));
        c.clear();
        m.draw(&mut c);
        assert_eq!(said(&c, "Experiment on: Shake"), 1);
        m.options.push(Opt::new("exp:crystal_regrow", "Crystals refill", &["off", "on"], "off", "on", "").in_tab("Experiments"));
        c.clear();
        m.draw(&mut c);
        assert_eq!(said(&c, "2 experiments on"), 1);
        // The row opens what is new: the new lines first and marked, the
        // first told in full beside the list.
        assert!(click(&mut m, &mut c, Hit::Build).is_empty());
        assert_eq!(m.page, Page::News);
        m.moved(None);
        c.clear();
        m.draw(&mut c);
        assert_eq!((said(&c, "NEW"), said(&c, "New since you last played"), said(&c, "On a build you have played")), (2, 1, 0));
        assert_eq!(said(&c, "2 changes since you last played (build 3098, 2026-11-17)"), 1);
        assert_eq!((said(&c, "What is new (2)"), said(&c, "Things to try (4)"), said(&c, "Build 3127")), (1, 1, 1));
        // A click on a line that was seen tells that one, and starts nothing.
        assert!(click(&mut m, &mut c, Hit::Line(4)).is_empty());
        assert_eq!(m.rows()[m.focus], Hit::Line(4));
        m.moved(None);
        c.clear();
        m.draw(&mut c);
        assert_eq!((said(&c, "New since you last played"), said(&c, "On a build you have played")), (0, 1));
        // Tab: the things to try. A click ticks one and the game is told;
        // Enter on the keyboard's row unticks one.
        m.key(KeyCode::Tab, true);
        assert_eq!(m.rows(), [Hit::Try(0), Hit::Try(1), Hit::Try(2), Hit::Try(3), Hit::Try(4), Hit::Back]);
        assert_eq!(click(&mut m, &mut c, Hit::Try(3)), vec![StartEvent::Tried(3, true)]);
        assert!(m.build.as_ref().unwrap().to_try[3].tried);
        m.key(KeyCode::ArrowUp, true);
        m.key(KeyCode::ArrowUp, true);
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Tried(1, false)]);
        c.clear();
        m.draw(&mut c);
        assert_eq!(said(&c, "Things to try (4)"), 1, "one ticked, one unticked: four are left");
        // Tab again goes back to what is new; Esc leaves for the main
        // page, on the row that led here.
        m.key(KeyCode::Tab, true);
        assert_eq!(m.rows()[0], Hit::Line(0));
        m.key(KeyCode::Escape, true);
        assert_eq!((m.page, m.rows()[m.focus]), (Page::Main, Hit::Build));
        // Nothing new: the row has no count and the page says so.
        m.build = Some(build_page(6, 0));
        c.clear();
        m.draw(&mut c);
        assert!(!c.runs.iter().any(|r| r.text.strip_suffix(" new").is_some_and(|n| n.parse::<u32>().is_ok())));
        m.show(Page::News);
        c.clear();
        m.draw(&mut c);
        assert_eq!((said(&c, "NEW"), said(&c, "Nothing new since you last played (build 3098, 2026-11-17)"), said(&c, "What is new")), (0, 1, 1));
        // A PC that has not played: all of it is new, and the page says why.
        let mut b = build_page(3, 3);
        b.last = None;
        m.build = Some(b);
        c.clear();
        m.draw(&mut c);
        assert_eq!((said(&c, "NEW"), said(&c, "All of it is new here: no round has been played on this PC yet")), (3, 1));
    }

    /// A menu with the game's own lists' sizes: 17 options on three tabs
    /// with the longest notes, eight missions and 46 key lines (the
    /// game's, 11-15), some of them long.
    fn full_menu() -> StartMenu {
        let long = "When the slime has eaten enough from its crystals, the slime near your soldiers and buildings creeps toward them, then lunges; the longest wait between surges in steps (1800 is 60 s); 0 is off";
        let mut options = vec![Opt::new("ui", "UI and text size", &["75%", "100%", "200%"], "100%", "200%", "Every panel, card, tooltip and this menu, over the screen's own scale; Ctrl + and Ctrl - anywhere")];
        for (k, tab) in [("map", "Planet"), ("planet", "Planet"), ("own", "Planet"), ("plants", "Planet")] {
            options.push(Opt::new(k, "Your own slime", &["off", "on"], "off", "on", "A green slime the squad sows and feeds; sandbox on the race world").in_tab(tab));
        }
        for k in ["mode", "rounds", "bullet", "dev"] {
            options.push(Opt::new(k, "Bullet speed", &["0", "30", "45", "60", "90"], "45", "0", "Dish cells a game second a shot flies; 0 is the instant ray"));
        }
        for k in ["panic", "wither", "energy_flow", "condense", "roam", "thicken", "surge", "flinch"] {
            options.push(Opt::new(k, "Shared food", &["0", "0.025", "0.05", "0.1"], "0.05", "0", long).in_tab("The slime"));
        }
        let missions = ["Landfall", "First contact", "The gaps", "Cut the cord", "Kill zone", "The nest", "Spore season", "Two slimes"]
            .iter()
            .map(|n| Entry { stem: n.to_lowercase(), name: n.to_string(), says: "Grow your squad to 12 and harvest 3 crystals at once, then hold them while the slime surges".into(), detail: "The Passes, The Swarmer".into(), glance: None })
            .collect();
        let keys = (0..46)
            .map(|k| match k % 5 {
                0 => ("Right click a half-built building".to_string(), "Back to building it (nothing paid again)".to_string()),
                1 => ("Esc".into(), "Let go of the squad: every squad runs on its own and WASD pans; Esc again: the menu".into()),
                _ => (format!("Ctrl + {k}"), "Make a group, select it".into()),
            })
            .collect();
        let mut m = StartMenu::new("Larder World", missions, options, keys);
        // What the build holds, with more lines than a screen has rows at
        // the big sizes, and an experiment on (the corner names it).
        m.build = Some(build_page(24, 9));
        m.options.push(Opt::new("exp:feel", "Shake and hit-stop", &["off", "on"], "off", "on", "The camera shakes on blasts").in_tab("Experiments"));
        m.binds = binds();
        m
    }

    /// Change keys' rows, as many as the window's (`bind_rows`), the
    /// longest words it has.
    fn binds() -> Vec<(KeyCode, String)> {
        super::super::keys::FREE.iter().take(27).enumerate().map(|(i, &k)| (k, if i % 3 == 0 { "Drain a crystal (build page: door)".to_string() } else { format!("Thing {i}") })).collect()
    }

    /// Replay a run (Direction 11-24): digits on the Run row type a seed
    /// (Backspace takes one back, too many to be a seed are refused); Past
    /// runs' "Play this run again" plays the run picked on its seed, but
    /// not over a run under way.
    #[test]
    fn a_run_can_be_played_again_on_its_seed() {
        let mut m = menu();
        m.runs = past_runs(5);
        m.show(Page::Main);
        assert_eq!(m.rows()[m.focus], Hit::Run);
        for d in [KeyCode::Digit4, KeyCode::Digit2, KeyCode::Digit7] {
            assert!(m.key(d, true).is_empty());
        }
        m.key(KeyCode::Backspace, true);
        assert_eq!(m.run_seed, "42");
        for _ in 0..30 {
            m.key(KeyCode::Digit9, true);
        }
        assert!(m.run_seed.parse::<u64>().is_ok(), "{}", m.run_seed);
        m.run_seed.clear();
        m.show(Page::Runs);
        assert!(m.rows().contains(&Hit::Replay));
        m.key(KeyCode::ArrowDown, true);
        m.key(KeyCode::ArrowDown, true);
        let mut c = Canvas::new((1920, 1080));
        m.draw(&mut c);
        let at = m.rows().iter().position(|&h| h == Hit::Replay).unwrap();
        m.focus = at;
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::Replay(m.runs[2].seed)]);
        m.run_live = true;
        assert!(m.key(KeyCode::Enter, true).is_empty());
        assert!(m.note.is_some(), "says why not");
    }

    /// Change keys (Direction 11-24): the key list's button opens it; a
    /// row waits for a key, which comes back as a bind of the row's key;
    /// a key that cannot move says so and keeps waiting; Esc lets the row
    /// go, and then goes back to the key list on its button.
    #[test]
    fn change_keys_waits_for_a_key_and_binds_it() {
        let mut m = full_menu();
        m.show(Page::Options);
        m.open_tab(m.tabs().len() - 1);
        assert_eq!(m.rows(), vec![Hit::Rebind, Hit::Back]);
        assert!(m.key(KeyCode::Enter, true).is_empty());
        assert_eq!(m.page, Page::Bind);
        assert_eq!(m.rows().len(), m.binds.len() + 2);
        m.key(KeyCode::ArrowDown, true);
        assert!(m.key(KeyCode::Enter, true).is_empty());
        assert_eq!(m.binding, Some(1));
        assert!(m.key(KeyCode::Digit3, true).is_empty());
        assert!(m.note.as_deref().is_some_and(|n| n.starts_with("3 stays")), "{:?}", m.note);
        assert_eq!(m.binding, Some(1), "still waiting");
        assert_eq!(m.key(KeyCode::KeyQ, true), vec![StartEvent::Bind(m.binds[1].0, KeyCode::KeyQ)]);
        assert_eq!(m.binding, None);
        m.key(KeyCode::Enter, true);
        m.key(KeyCode::Escape, true);
        assert_eq!((m.page, m.binding), (Page::Bind, None), "Esc lets the row go first");
        let reset = m.rows().iter().position(|&h| h == Hit::ResetKeys).unwrap();
        m.focus = reset;
        assert_eq!(m.key(KeyCode::Enter, true), vec![StartEvent::ResetKeys]);
        m.key(KeyCode::Escape, true);
        assert_eq!(m.page, Page::Keys);
        assert_eq!(m.rows()[m.focus], Hit::Rebind);
        assert!(m.tabbed(), "still a tab of Options");
        m.key(KeyCode::Escape, true);
        assert_eq!(m.page, Page::Main);
    }

    /// The owner, 11-15 17:31Z: "Having to scroll is horrible. That's not
    /// professional." The main page, every Options tab, every page of the
    /// key list and the campaign fit one screen at the worst sizes (16:9 and 21:9 at
    /// 200%, a small laptop at 175%, the window as it opens at 125%, and
    /// smaller than the game opens): nothing scrolls, every button and
    /// word is on the screen, no two words' glyphs touch, none under 12.5
    /// units, and the options' tabs and the campaign need no second page
    /// at any of them. The shop joins with its new layout.
    #[test]
    fn the_menu_pages_fit_one_screen() {
        let sizes = [((1920, 1080), 2.0), ((1280, 540), 2.0), ((1280, 720), 2.0), ((1920, 1080), 1.0), ((1280, 800), 1.75), ((1600, 972), 1.25), ((640, 400), 1.0), ((2560, 1440), 3.0), ((3840, 2160), 2.5)];
        for (screen, user) in sizes {
            let (sw, sh) = (screen.0 as f32, screen.1 as f32);
            let mut m = full_menu();
            let mut c = Canvas::new(screen);
            c.ui.user = user;
            let s = (c.ui.px(screen) * 20.0 + 1e-3).floor() / 20.0;
            let check = |m: &StartMenu, c: &Canvas, at: &str| {
                assert!(!m.scrolls(), "{at}: scrolls by {}", m.scroll_max);
                for (r, h) in &m.hits {
                    assert!(r.x >= -0.5 && r.y >= -0.5 && r.right() <= sw + 0.5 && r.bottom() <= sh + 0.5, "{at}: {h:?} {r:?} off the screen");
                }
                assert!(matches!(m.page, Page::Main | Page::Shop) || m.hits.iter().any(|(_, h)| *h == Hit::Back), "{at}: no Back");
                let runs: Vec<_> = c.runs.iter().filter(|t| t.ink.0 < t.ink.2).collect();
                for (k, t) in runs.iter().enumerate() {
                    assert!(t.ink.0 >= 0.0 && t.ink.1 >= 0.0 && t.ink.2 <= sw && t.ink.3 <= sh, "{at}: {:?} {:?} off the screen", t.text, t.ink);
                    // (A run strip's planet numbers sit in their dots, as
                    // small as the dots: `run_strip`.)
                    let dot = t.text.len() <= 2 && t.text.bytes().all(|b| b.is_ascii_digit());
                    assert!(dot || t.px >= 12.5 * s - 0.01, "{at}: {:?} at {} px, under 12.5 x {s}", t.text, t.px);
                    for u in &runs[k + 1..] {
                        let apart = t.ink.2 <= u.ink.0 || u.ink.2 <= t.ink.0 || t.ink.3 <= u.ink.1 || u.ink.3 <= t.ink.1;
                        assert!(apart, "{at}: {:?} {:?} and {:?} {:?} overlap", t.text, t.ink, u.text, u.ink);
                    }
                }
            };
            let draw = |m: &mut StartMenu, c: &mut Canvas| {
                for _ in 0..2 {
                    c.clear();
                    m.draw(c);
                }
            };
            // Each Options tab, every row focused in turn (the note shows
            // the focused one's), with every option moved off its default
            // (the note's longest: its "back to" button).
            m.show(Page::Options);
            for tab in 0..4 {
                m.open_tab(tab);
                for row in 0..m.rows().len() {
                    m.focus = row;
                    draw(&mut m, &mut c);
                    let at = format!("{screen:?} at {user}, Options tab {tab} row {row}");
                    check(&m, &c, &at);
                    assert_eq!(m.sheets(), 1, "{at}: the tab takes {} pages", m.sheets());
                }
            }
            // The key list, page by page.
            m.open_tab(4);
            assert_eq!(m.page, Page::Keys);
            draw(&mut m, &mut c);
            let pages = m.sheets();
            for k in 0..pages {
                draw(&mut m, &mut c);
                check(&m, &c, &format!("{screen:?} at {user}, Keys page {k} of {pages}"));
                assert_eq!(m.sheet, k);
                m.key(KeyCode::ArrowRight, true);
            }
            // (How many pages the game's own key list takes: the window's
            // test `the_menus_real_lists_fit_one_screen`.)
            assert!(pages >= 1);
            // Change keys, every row focused, one waiting for its key.
            m.show(Page::Bind);
            for row in 0..m.rows().len() {
                m.focus = row;
                m.binding = (row == 2).then_some(2);
                draw(&mut m, &mut c);
                let h = m.rows()[row];
                let at = format!("{screen:?} at {user}, Change keys {h:?}");
                check(&m, &c, &at);
                assert!(m.rect_of(h).is_some(), "{at}: not drawn when focused");
            }
            m.binding = None;
            // The campaign, each mission focused in turn.
            m.show(Page::Missions);
            for row in 0..m.rows().len() {
                m.focus = row;
                draw(&mut m, &mut c);
                let at = format!("{screen:?} at {user}, Campaign row {row}");
                check(&m, &c, &at);
                assert_eq!(m.sheets(), 1, "{at}: the campaign takes {} pages", m.sheets());
            }
            // The build page: what is new with every line focused in turn
            // (its page follows, the note tells it in full, the longest
            // shrunk to fit), then the things to try.
            for tab in 0..2 {
                m.open_news_tab(tab);
                for row in 0..m.rows().len() {
                    m.focus = row;
                    draw(&mut m, &mut c);
                    let h = m.rows()[row];
                    let at = format!("{screen:?} at {user}, build page tab {tab}, {h:?}");
                    check(&m, &c, &at);
                    assert!(m.rect_of(h).is_some(), "{at}: not drawn when focused");
                }
            }
            // The record: the past runs and the slimes met, each row or
            // tile focused in turn (its page follows, the pane tells it).
            // Not here until the 4K films (11-24): both scrolled at 250%
            // on 2160 lines.
            m.runs = past_runs(30);
            m.met = met_list();
            m.notes = notes_list();
            for page in [Page::Runs, Page::Met, Page::Notes] {
                m.show(page);
                for row in 0..m.rows().len() {
                    m.focus = row;
                    draw(&mut m, &mut c);
                    let h = m.rows()[row];
                    let at = format!("{screen:?} at {user}, {page:?}, {h:?}");
                    check(&m, &c, &at);
                    assert!(m.rect_of(h).is_some(), "{at}: not drawn when focused");
                }
            }
            // The main page with every row it can have (Random planet, the
            // map editor, what is new) and a notice, each row focused in
            // turn, its caption box beside it.
            m.planets = true;
            m.edit_maps = true;
            m.notice = Some("The map editor did not start: larder-edit was not found next to the game".into());
            m.show(Page::Main);
            for row in 0..m.rows().len() {
                m.focus = row;
                draw(&mut m, &mut c);
                check(&m, &c, &format!("{screen:?} at {user}, main row {row}"));
            }
            // The run's shop (as a run has it, and with 30 cards, a full
            // bag that pages, and a six-slot gun) and the gun range's
            // armory (with a small bag and a full one): every tab with each
            // of its rows picked (the pane tells it), and on the first tab
            // the gun's, the bag's and the bottom bar's too.
            let mut big = shop(30);
            big.slots = 6;
            for (name, sh) in [("shop", shop(14)), ("full shop", big), ("armory", armory(3)), ("full armory", armory(14)), ("loadouts", with_loadouts(shop(14), 5)), ("six loadouts", with_loadouts(shop(14), 6))] {
                m.shop = Some(sh);
                m.show(Page::Shop);
                draw(&mut m, &mut c);
                check(&m, &c, &format!("{screen:?} at {user}, {name}, nothing picked"));
                for tab in 0..m.shop_tabs().len() {
                    m.open_shop_tab(tab);
                    let n = if tab == 0 { m.rows().len() } else { m.shop_tabs()[tab].rows.len() };
                    for row in 0..n {
                        (m.focus, m.picked, m.follow) = (row, true, true);
                        draw(&mut m, &mut c);
                        let h = m.rows()[row];
                        let at = format!("{screen:?} at {user}, {name} tab {tab}, {h:?} picked");
                        check(&m, &c, &at);
                        assert!(m.rect_of(h).is_some(), "{at}: not drawn");
                    }
                }
            }
        }
    }

    /// A list longer than the screen holds pages, not scrolls: 30
    /// missions and 30 options on a tab at 200% on 1080 lines, every row
    /// reached by the keyboard and by the pager's arrows, and back.
    #[test]
    fn a_long_list_pages_instead_of_scrolling() {
        let mut m = full_menu();
        m.missions = (0..30).map(|i| Entry { stem: format!("{i}"), name: format!("Mission {i}"), says: "Do it".into(), detail: "The Fork".into(), glance: None }).collect();
        for k in 0..30 {
            m.options.push(Opt::new(&format!("o{k}"), "An option", &["0", "1"], "0", "0", "What it does").in_tab("The slime"));
        }
        let mut c = Canvas::new((1920, 1080));
        c.ui.user = 2.0;
        for page in [Page::Missions, Page::Options] {
            m.show(page);
            if page == Page::Options {
                m.open_tab(2);
            }
            c.clear();
            m.draw(&mut c);
            let pages = m.sheets();
            assert!(pages >= 3, "{page:?}: {pages} pages");
            // The keyboard: every row drawn when focused, the page following.
            for row in 0..m.rows().len() {
                m.focus = row;
                c.clear();
                m.draw(&mut c);
                let h = m.rows()[row];
                assert!(m.rect_of(h).is_some(), "{page:?}: row {row} {h:?} not drawn when focused");
                assert!(!m.scrolls(), "{page:?}: scrolls");
            }
            // The pager's arrows: on, round to the first, and back.
            m.focus = 0;
            c.clear();
            m.draw(&mut c);
            for k in 1..=pages {
                click(&mut m, &mut c, Hit::Flip(1));
                assert_eq!(m.sheet, k % pages, "{page:?}: page {k}");
            }
            click(&mut m, &mut c, Hit::Flip(-1));
            assert_eq!(m.sheet, pages - 1);
        }
    }
}
