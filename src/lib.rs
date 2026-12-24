//! Ricochete: toda a simulação do jogo. O JavaScript só desenha, toca sons e lê o toque.
pub mod game;
pub use game::Game;

use std::cell::RefCell;

thread_local!(static GAME: RefCell<Game> = RefCell::new(Game::new(1, 640.0)));

fn with<T>(f: impl FnOnce(&mut Game) -> T) -> T {
    GAME.with(|g| f(&mut g.borrow_mut()))
}

#[no_mangle]
pub extern "C" fn start(seed: u32, height: f32, extra_life: u32, extra_focus: u32, extra_power: u32) {
    with(|g| {
        *g = Game::new(seed, height);
        g.apply_perma(extra_life, extra_focus, extra_power);
        g.begin();
    })
}
#[no_mangle]
pub extern "C" fn update(dt: f32) {
    with(|g| {
        g.update(dt);
        g.render();
    })
}
#[no_mangle]
pub extern "C" fn aim(dx: f32, dy: f32) {
    with(|g| g.set_aim(dx, dy))
}
#[no_mangle]
pub extern "C" fn release() {
    with(|g| g.release())
}
#[no_mangle]
pub extern "C" fn cancel_aim() {
    with(|g| g.aim = None)
}
#[no_mangle]
pub extern "C" fn choose(i: u32) {
    with(|g| g.choose(i as usize))
}
#[no_mangle]
pub extern "C" fn endless() {
    with(|g| g.continue_endless())
}
#[no_mangle]
pub extern "C" fn draw_ptr() -> *const f32 {
    with(|g| g.draw.as_ptr())
}
#[no_mangle]
pub extern "C" fn draw_len() -> usize {
    with(|g| g.draw.len())
}
#[no_mangle]
pub extern "C" fn hud_ptr() -> *const f32 {
    with(|g| g.hud.as_ptr())
}
#[no_mangle]
pub extern "C" fn events_ptr() -> *const f32 {
    with(|g| g.events.as_ptr())
}
#[no_mangle]
pub extern "C" fn events_len() -> usize {
    with(|g| g.events.len())
}
#[no_mangle]
pub extern "C" fn clear_events() {
    with(|g| g.events.clear())
}
