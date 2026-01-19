#[cfg(all(debug_assertions, target_os = "macos"))]
use std::ffi::CStr;

use sdl3::{
    gpu::{Device, ShaderFormat},
    sys::{
        loadso::{SDL_LoadFunction, SDL_LoadObject, SDL_UnloadObject},
        stdinc::SDL_FunctionPointer,
    },
};

#[cfg(all(debug_assertions, target_os = "macos"))]
const LIB_PATH: &CStr = c"target/debug/libgame.dylib";

#[cfg(all(not(debug_assertions), target_os = "macos"))]
const LIB_PATH: &CStr = c"target/release/libgame.dylib";

#[cfg(all(debug_assertions, target_os = "windows"))]
const LIB_PATH: &CStr = c"target/debug/game.dll";

#[cfg(all(not(debug_assertions), target_os = "windows"))]
const LIB_PATH: &CStr = c"target/release/game.dll";

#[cfg(all(debug_assertions, target_os = "linux"))]
const LIB_PATH: &CStr = c"target/debug/libgame.so";

#[cfg(all(not(debug_assertions), target_os = "linux"))]
const LIB_PATH: &CStr = c"target/release/libgame.so";

const UPDATE_GAME: &CStr = c"update_game";

type UpdateFn = extern "C" fn(device: &Device);

fn main() {
    let handle;
    let mut update: UpdateFn;

    unsafe {
        handle = SDL_LoadObject(LIB_PATH.as_ptr());
        if handle.is_null() {
            panic!("Failed to load DLL");
        }

        let func: SDL_FunctionPointer = SDL_LoadFunction(handle, UPDATE_GAME.as_ptr());
        if func.is_none() {
            panic!("Failed to find symbol");
        }
        update = std::mem::transmute(func);
    }
    // Give us access to windowing and input events
    let sdl_context = sdl3::init().unwrap();

    // Windowing
    let video_subsystem = sdl_context.video().expect("Unable to get video subsystem");

    let window = video_subsystem
        .window("Game", 800, 600)
        .high_pixel_density()
        .position_centered()
        .build()
        .expect("Unable to create window");

    let device = sdl3::gpu::Device::new(
        // TODO: Support more shader formats.
        ShaderFormat::MSL | ShaderFormat::SPIRV,
        cfg!(debug_assertions),
    )
    .expect("Unable to create GPU device")
    .with_window(&window) // Attach to window
    .expect("Unable to attach GPU device to window");

   
    update(&device);

    unsafe { SDL_UnloadObject(handle) };
}
