use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Draw the two ascending pennants at icon resolution.
    let mut rgba = Vec::new();
    for y in 0i32..64 {
        for x in 0i32..64 {
            let dx = ((x - 32).abs() - 18).max(0);
            let dy = ((y - 32).abs() - 18).max(0);
            let c = if dx * dx + dy * dy > 196 {
                [0, 0, 0, 0]
            } else if (14..26).contains(&x) && y >= 23 - (x - 14) / 2 && y <= 49 - (x - 14) / 2 {
                [121, 174, 255, 255]
            } else if (31..49).contains(&x) && y >= 16 - (x - 31) / 2 && y <= 53 - (x - 31) / 2 {
                [100, 233, 193, 255]
            } else {
                [20, 29, 44, 255]
            };
            rgba.extend(c);
        }
    }
    fs::write(out.join("icon.rgba"), &rgba).unwrap();
    let mut ico = vec![0u8, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for n in [
        40u32 + 16384 + 512,
        22,
        40,
        64,
        128,
        0x200001,
        0,
        16384,
        0,
        0,
        0,
        0,
    ] {
        ico.extend(n.to_le_bytes());
    }
    for line in rgba.chunks(256).rev() {
        for px in line.chunks(4) {
            ico.extend([px[2], px[1], px[0], px[3]]);
        }
    }
    ico.extend([0u8; 512]);
    let icon = out.join("desk.ico");
    fs::write(&icon, ico).unwrap();
    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon.to_str().unwrap())
        .set("ProductName", "League Desk")
        .set("FileDescription", "League Desk");
    res.compile().expect("Windows resource compiler");
}
