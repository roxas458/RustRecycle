fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("rustrecycle.ico");
    let mut ico = vec![0,0,1,0,1,0,32,32,0,0,1,0,32,0];
    let size = 40u32 + 32*32*4 + 32*4;
    ico.extend(size.to_le_bytes()); ico.extend(22u32.to_le_bytes());
    ico.extend(40u32.to_le_bytes()); ico.extend(32i32.to_le_bytes()); ico.extend(64i32.to_le_bytes());
    ico.extend(1u16.to_le_bytes()); ico.extend(32u16.to_le_bytes());
    ico.extend([0u8;24]);
    for y in (0..32).rev() { for x in 0..32 {
        let inside = (x as i32-16).pow(2)+(y as i32-16).pow(2)<=225;
        let white = ((9..23).contains(&x)&&(13..25).contains(&y)) || ((7..25).contains(&x)&&(9..12).contains(&y)) || ((13..19).contains(&x)&&(7..9).contains(&y));
        ico.extend(if white {[248,248,240,255]} else if inside {[98,92,24,255]} else {[0,0,0,0]});
    }}
    ico.extend([0u8;128]);
    std::fs::write(&path,ico).expect("write icon");
    winresource::WindowsResource::new().set_icon(path.to_str().unwrap()).compile().expect("embed Windows icon");
}
