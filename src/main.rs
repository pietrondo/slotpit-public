// Desktop entry point. The game itself lives in `src/lib.rs`, which is also
// compiled as a cdylib for Android (`cargo apk`).
fn main() {
    slotpit::main();
}
