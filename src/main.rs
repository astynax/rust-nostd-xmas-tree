#![no_std]

extern crate std;

use std::io;

#[inline]
fn put_line(out: &mut impl std::io::Write, pad: usize, buf: &[char], n: usize) {
    for _ in 0..pad {
        write!(out, " ").ok();
    };
    for &c in buf.iter().take(n) {
        write!(out, "\x1b[38;5;{}m{}\x1b[0m", colorize(c), c).ok();
    };
    writeln!(out).ok();
    out.flush().ok();
}

#[inline]
fn colorize(c: char) -> u8 {
    match c { '|' => 94, '0' => 40, '1' => 202, _ => 22 }
}


#[inline]
fn char_at(i: usize) -> char {
    if i == 0 { '|' } else { ['+', '0', '+', '1'][(i - 1) % 4] }
}

#[inline]
fn push_rev(buf: &mut [char], l: usize, c: char) {
    for i in 0..=(l / 2) {
        buf.swap(i, l - i);
    }
    buf[0] = c;
}

fn main() {
    const N: usize = 18;
    let mut buf = [' '; N];
    let mut out = io::stdout();
    for i in 0..N {
        push_rev(&mut buf, i, char_at(i));
        put_line(&mut out, (N - i) / 2, &buf, i + 1);
    }
}
