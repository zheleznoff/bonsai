use crate::palette::Rgb;

pub const BEGIN_SYNC_FRAME: &[u8] = b"\x1b[?2026h\x1b[H";
pub const END_SYNC_FRAME: &[u8] = b"\x1b[0m\x1b[?2026l";
pub const RESET_BG: &[u8] = b"\x1b[49m";

#[inline]
pub fn push_fg_rgb(buf: &mut Vec<u8>, c: Rgb) {
    buf.extend_from_slice(b"\x1b[38;2;");
    push_u8(buf, c.r);
    buf.push(b';');
    push_u8(buf, c.g);
    buf.push(b';');
    push_u8(buf, c.b);
    buf.push(b'm');
}

#[inline]
pub fn push_bg_rgb(buf: &mut Vec<u8>, c: Rgb) {
    buf.extend_from_slice(b"\x1b[48;2;");
    push_u8(buf, c.r);
    buf.push(b';');
    push_u8(buf, c.g);
    buf.push(b';');
    push_u8(buf, c.b);
    buf.push(b'm');
}

#[inline]
pub fn push_char(buf: &mut Vec<u8>, ch: char) {
    let mut utf8 = [0u8; 4];
    let encoded = ch.encode_utf8(&mut utf8);
    buf.extend_from_slice(encoded.as_bytes());
}

#[inline]
fn push_u8(buf: &mut Vec<u8>, n: u8) {
    if n >= 100 {
        buf.push(b'0' + (n / 100));
        buf.push(b'0' + ((n / 10) % 10));
        buf.push(b'0' + (n % 10));
    } else if n >= 10 {
        buf.push(b'0' + (n / 10));
        buf.push(b'0' + (n % 10));
    } else {
        buf.push(b'0' + n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_truecolor_fg_and_bg_sequences() {
        let mut buf = Vec::new();
        push_fg_rgb(&mut buf, Rgb::new(5, 42, 255));
        push_bg_rgb(&mut buf, Rgb::new(0, 128, 9));
        assert_eq!(
            String::from_utf8(buf).unwrap(),
            "\x1b[38;2;5;42;255m\x1b[48;2;0;128;9m"
        );
    }
}
