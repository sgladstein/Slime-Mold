//! **Save and resume A** (Milestone 2, Direction 2026-11-24): the whole
//! game mid-planet, written out and read back. Step C (the pause menu's
//! line, #748) relanded the planet fresh from the run save; this keeps the
//! planet as it was.
//!
//! The save is bincode (serde, no field names): a header (`HEAD`, the
//! build's commit, the caller's tag), the world's state
//! (`World::save_state`: on the GPU, every engine buffer read back) and
//! the `Game` without its world. Only the build that wrote a save reads
//! it, since any change to a saved struct would read as garbage; a save
//! from another build, or for another planet (the tag), is refused, and
//! the window relands the planet as step C did.
//!
//! The world is not in the serde tree: `from_save` takes a world built fresh
//! for the same planet, reads the world's state into it, and hands it to
//! the deserializer through a parking slot (`parked`), the `Game::world`
//! field's serde default.

use super::{Game, World};
use std::any::Any;
use std::cell::RefCell;

/// The save's first words; a new layout of the header bumps the number.
pub const HEAD: &str = "plasmodia planet save 1";

thread_local! {
    static PARKED: RefCell<Option<Box<dyn Any>>> = const { RefCell::new(None) };
}

/// The world `from_save` parked, for `Game::world`'s serde default. Only
/// `Game::from_save` deserializes a `Game`.
pub(super) fn parked<W: 'static>() -> W {
    PARKED.with(|p| p.borrow_mut().take()).and_then(|b| b.downcast::<W>().ok()).map(|b| *b).expect("a Game is only read by Game::from_save")
}

fn put<T: serde::Serialize + ?Sized>(out: &mut Vec<u8>, v: &T) -> Result<(), String> {
    bincode::serialize_into(out, v).map_err(|e| format!("save: {e}"))
}

fn get<T: serde::de::DeserializeOwned>(r: &mut &[u8]) -> Result<T, String> {
    bincode::deserialize_from(r).map_err(|e| format!("load: {e}"))
}

/// A save under way (`Game::save_later`): the header and the game in hand,
/// the world's state perhaps still on the GPU.
pub struct Later {
    head: Vec<u8>,
    world: Box<dyn super::world::Pending>,
    tail: Vec<u8>,
}

impl Later {
    /// The save's bytes, waiting for the world's if they are not back yet.
    pub fn bytes(self) -> Result<Vec<u8>, String> {
        let Later { mut head, world, tail } = self;
        let state = world.bytes()?;
        // Room for all of it at once: `put` grows `head` to the world's
        // bytes exactly, and the tail's few bytes after them then doubled
        // the whole save (12-11: a step 5-6 save is ~250 MB, and the
        // look-ahead's 496 MB block failed on the PC's 8 GB with four
        // games side by side).
        head.reserve_exact(8 + state.len() + tail.len());
        put(&mut head, &state)?;
        head.extend_from_slice(&tail);
        Ok(head)
    }
}

/// A save's build and tag, read without building a world (the window
/// checks a save before landing its planet).
pub fn peek(bytes: &[u8]) -> Result<(String, String), String> {
    let mut r = bytes;
    let head: String = get(&mut r)?;
    if head != HEAD {
        return Err(format!("load: not a planet save ({head:?})"));
    }
    Ok((get(&mut r)?, get(&mut r)?))
}

impl<W: World + 'static> Game<W> {
    /// The whole game (a step still running is finished): `tag` names the planet (the window's
    /// planet and run), checked by `from_save`.
    pub fn save(&mut self, tag: &str) -> Result<Vec<u8>, String> {
        self.save_later(tag)?.bytes()
    }

    /// `save` without waiting for the GPU (the window's F9 and autosave,
    /// 2026-11-30): the game is written now, the world's buffers are
    /// copied on the GPU, and `Later::bytes` (on a thread) puts them
    /// together, byte for byte what `save` writes.
    pub fn save_later(&mut self, tag: &str) -> Result<Later, String> {
        // A step the world is still running is finished first.
        self.finish_step();
        // A walking field still building on its thread is waited for: a
        // thread can't be written.
        self.raids.settle_ways();
        self.bosses.settle_ways();
        self.waves.settle_way();
        let mut head = Vec::new();
        put(&mut head, HEAD)?;
        put(&mut head, crate::build::build().commit)?;
        put(&mut head, tag)?;
        let world = self.world.save_later()?;
        let mut tail = Vec::new();
        put(&mut tail, &*self)?;
        Ok(Later { head, world, tail })
    }

    /// The game `save` wrote, on `world`, built fresh for the same planet.
    /// Refuses a save from another build or with another tag.
    pub fn from_save(bytes: &[u8], tag: &str, mut world: W) -> Result<Self, String> {
        let mut r = bytes;
        let head: String = get(&mut r)?;
        if head != HEAD {
            return Err(format!("load: not a planet save ({head:?})"));
        }
        let commit: String = get(&mut r)?;
        let here = crate::build::build().commit;
        if commit != here {
            return Err(format!("load: saved by build {commit}, this is {here}"));
        }
        let saved: String = get(&mut r)?;
        if saved != tag {
            return Err(format!("load: the save is of {saved:?}, not {tag:?}"));
        }
        // The world's bytes read in place, not copied out (bincode writes a
        // `Vec<u8>` as its u64 length and the bytes): a copy was another
        // ~250 MB a load on step 5-6 planets.
        let n: u64 = get(&mut r)?;
        let n = usize::try_from(n).ok().filter(|&n| n <= r.len()).ok_or("load: the world's bytes run past the save")?;
        let (state, rest) = r.split_at(n);
        r = rest;
        world.load_state(state)?;
        PARKED.with(|p| *p.borrow_mut() = Some(Box::new(world)));
        let g: Result<Game<W>, String> = get(&mut r);
        // A read that failed before the world field leaves it parked.
        PARKED.with(|p| p.borrow_mut().take());
        let g = g?;
        if !r.is_empty() {
            return Err(format!("load: {} bytes left over", r.len()));
        }
        Ok(g)
    }
}
