use std::fs::{self, File};
use std::io::Read;

const SZ: usize = 2048;

fn b32(v: u32) -> [u8; 8] {
    let mut b = [0u8; 8];
    b[0] = v as u8;
    b[1] = (v >> 8) as u8;
    b[2] = (v >> 16) as u8;
    b[3] = (v >> 24) as u8;
    b[4] = (v >> 24) as u8;
    b[5] = (v >> 16) as u8;
    b[6] = (v >> 8) as u8;
    b[7] = v as u8;
    b
}
fn b16(v: u16) -> [u8; 4] {
    let mut b = [0u8; 4];
    b[0] = v as u8;
    b[1] = (v >> 8) as u8;
    b[2] = (v >> 8) as u8;
    b[3] = v as u8;
    b
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut boot_buf = Vec::new();
    File::open(&args[1]).unwrap().read_to_end(&mut boot_buf).unwrap();
    let bs = (boot_buf.len() + SZ - 1) / SZ;

    let cat_sec = 19usize;
    let bf_sec = 20usize;
    let rd_sec = bf_sec;
    let pt_l_sec = rd_sec + 1;
    let pt_m_sec = pt_l_sec + 1;
    let boot_sec = pt_m_sec + 1;
    let total = boot_sec + bs + 10;

    let mut iso = vec![0u8; total * SZ];
    let mut ws = |s: usize, d: &[u8]| iso[s*SZ..s*SZ+d.len()].copy_from_slice(d);

    // PVD sector 16
    let mut pvd = vec![0u8; SZ];
    pvd[0] = 1; pvd[1..6].copy_from_slice(b"CD001"); pvd[6] = 1;
    pvd[8..40].copy_from_slice(&{ let mut x = [0x20u8;32]; x[..17].copy_from_slice(b"COMETOS BOOT DISK"); x });
    pvd[40..48].copy_from_slice(&b32(total as u32));
    pvd[80..84].copy_from_slice(&b16(1));
    pvd[84..88].copy_from_slice(&b16(1));
    pvd[88..92].copy_from_slice(&b16(SZ as u16));
    pvd[92..100].copy_from_slice(&b32(28));
    pvd[108..112].copy_from_slice(&(pt_m_sec as u32).to_be_bytes());
    let mut dir = [0u8; 34];
    dir[0] = 34;
    dir[2..10].copy_from_slice(&b32(rd_sec as u32));
    dir[10..18].copy_from_slice(&b32(SZ as u32));
    dir[18] = 0x02; dir[25] = 1; dir[28..32].copy_from_slice(&b16(1));
    pvd[156..190].copy_from_slice(&dir);
    ws(16, &pvd);

    // Boot VD sector 17
    let mut bvd = vec![0u8; SZ];
    bvd[0] = 0; bvd[1..6].copy_from_slice(b"CD001"); bvd[6] = 1; bvd[7] = 0x60;
    bvd[39..71].copy_from_slice(&{ let mut x = [0u8;32]; x[..23].copy_from_slice(b"EL TORITO SPECIFICATION"); x });
    bvd[71..79].copy_from_slice(&b32(cat_sec as u32));
    ws(17, &bvd);

    // VD terminator sector 18
    let mut vd = vec![0u8; SZ];
    vd[0] = 255; vd[1..6].copy_from_slice(b"CD001"); vd[6] = 1;
    ws(18, &vd);

    // Boot catalog sector 19
    let mut bc = vec![0u8; SZ];
    bc[0] = 1; bc[1] = 0; bc[4..9].copy_from_slice(b"VETOS");
    let mut csum = 0u8;
    for i in 0..16 { csum = csum.wrapping_add(bc[i]); }
    bc[14] = (0x100u16 - csum as u16).wrapping_rem(256) as u8;
    bc[32] = 1; bc[33] = 0;
    bc[40..44].copy_from_slice(&b16(bs as u16));
    bc[44..52].copy_from_slice(&b32(boot_sec as u32));
    ws(19, &bc);

    // Path tables
    let pt_l = { let mut x = vec![0u8;SZ]; x[0]=1; x[2..6].copy_from_slice(&(pt_l_sec as u32).to_le_bytes()); x[6]=1; x[7]=0; x[8]=0; x[10]=0; x };
    ws(pt_l_sec, &pt_l);
    let pt_m = { let mut x = vec![0u8;SZ]; x[0]=1; x[2..6].copy_from_slice(&(pt_l_sec as u32).to_be_bytes()); x[6]=1; x[7]=0; x[8]=0; x[10]=0; x };
    ws(pt_m_sec, &pt_m);

    // Root directory
    let rd = {
        let mut x = vec![0u8; SZ];
        let mut e = [0u8; 34];
        e[0]=34; e[2..10].copy_from_slice(&b32(rd_sec as u32)); e[10..18].copy_from_slice(&b32(SZ as u32));
        e[18]=0x02; e[25]=1; e[28..32].copy_from_slice(&b16(1));
        x[0..34].copy_from_slice(&e);
        let mut e2 = [0u8; 34];
        e2[0]=34; e2[2..10].copy_from_slice(&b32(rd_sec as u32)); e2[10..18].copy_from_slice(&b32(SZ as u32));
        e2[18]=0x02; e2[25]=1; e2[28..32].copy_from_slice(&b16(1)); e2[32]=1;
        x[34..68].copy_from_slice(&e2);
        x
    };
    ws(rd_sec, &rd);

    // Boot file
    iso[boot_sec*SZ..boot_sec*SZ+boot_buf.len()].copy_from_slice(&boot_buf);

    fs::write(&args[2], &iso).unwrap();
    println!("ISO: {} ({:.2} MiB, {} sectors)", args[2], iso.len() as f64/1048576.0, total);
}
