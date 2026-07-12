use spin::Mutex;

pub static LAST_KEY: Mutex<Option<char>> = Mutex::new(None);

const KEYMAP: [Option<char>; 128] = {
    let mut map = [None; 128];
    map[0x01] = Some('\x1b');
    map[0x02] = Some('1');
    map[0x03] = Some('2');
    map[0x04] = Some('3');
    map[0x05] = Some('4');
    map[0x06] = Some('5');
    map[0x07] = Some('6');
    map[0x08] = Some('7');
    map[0x09] = Some('8');
    map[0x0a] = Some('9');
    map[0x0b] = Some('0');
    map[0x0e] = Some('\x7f');
    map[0x0f] = Some('\t');
    map[0x1c] = Some('\n');
    map[0x39] = Some(' ');
    map[0x10] = Some('q');
    map[0x11] = Some('w');
    map[0x12] = Some('e');
    map[0x13] = Some('r');
    map[0x14] = Some('t');
    map[0x15] = Some('y');
    map[0x16] = Some('u');
    map[0x17] = Some('i');
    map[0x18] = Some('o');
    map[0x19] = Some('p');
    map[0x1e] = Some('a');
    map[0x1f] = Some('s');
    map[0x20] = Some('d');
    map[0x21] = Some('f');
    map[0x22] = Some('g');
    map[0x23] = Some('h');
    map[0x24] = Some('j');
    map[0x25] = Some('k');
    map[0x26] = Some('l');
    map[0x2c] = Some('z');
    map[0x2d] = Some('x');
    map[0x2e] = Some('c');
    map[0x2f] = Some('v');
    map[0x30] = Some('b');
    map[0x31] = Some('n');
    map[0x32] = Some('m');
    map[0x33] = Some(',');
    map[0x34] = Some('.');
    map[0x35] = Some('/');
    map[0x1a] = Some('[');
    map[0x1b] = Some(']');
    map[0x2b] = Some('\\');
    map[0x27] = Some(';');
    map[0x28] = Some('\'');
    map
};

pub fn handle_scancode(scancode: u8) {
    if scancode & 0x80 != 0 {
        return;
    }
    if let Some(c) = KEYMAP.get(scancode as usize).copied().flatten() {
        *LAST_KEY.lock() = Some(c);
    }
}

pub fn read_key() -> Option<char> {
    let mut key = LAST_KEY.lock();
    let c = *key;
    *key = None;
    c
}
