use opentui_sys::*;

fn main() {
    println!("Testing OpenTUI Rust bindings...");

    unsafe {
        let buffer = createOptimizedBuffer(480, 360, false);
        let width = getBufferWidth(buffer);
        assert_eq!(width, 480);
        destroyOptimizedBuffer(buffer);
    }

    println!("All bindings loaded successfully!");
}
