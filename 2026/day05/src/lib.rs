#![allow(nonstandard_style)]

use std::hint::unreachable_unchecked;

pub mod p1;
pub mod p2;

#[derive(Debug, Clone, Copy)]
enum Button {
    /// Append
    Apnd(u32),
    Mul(u32),
    Div(u32),
    /// Replace
    Rep(u32, u32),
    Oct,
    Bksp,
    End,
}

#[inline]
fn byte2int(b: u8) -> u32 {
    (b - b'0') as u32
}

fn parse_btn(btn: &[u8]) -> Button {
    if btn.len() < 2 {
        unsafe { unreachable_unchecked() };
    }

    // ignore brackets
    let btn = unsafe { btn.get_unchecked(1..btn.len() - 1) };

    if btn.len() < 1 {
        unsafe { unreachable_unchecked() };
    }

    use Button::*;

    if btn[0] == b'*' {
        Mul(byte2int(btn[1]))
    } else if btn[0] == b'/' {
        Div(byte2int(btn[1]))
    } else if btn[0] == b'o' {
        Oct
    } else if btn[0] == b'b' {
        Bksp
    } else if btn.len() == 4 {
        let a = byte2int(btn[0]);
        let b = byte2int(btn[3]);
        Rep(a, b)
    } else {
        Apnd(byte2int(btn[0]))
    }
}

#[inline]
fn is_end(btn: &Button) -> bool {
    if let &Button::End = btn { true } else { false }
}

fn unrolled_rep(mut input: u32, rep: u32, with: u32) -> u32 {
    if input > 9999 {
        unsafe { unreachable_unchecked() };
    }

    // Leading zeros are not digits: only replace a position if the number
    // actually has that digit.
    let orig = input;
    let mut new = 0;

    let d = input % 10;
    input = input / 10;
    let b = if d == rep { with } else { d };
    new += b;

    let d = input % 10;
    input = input / 10;
    let b = if d == rep && orig >= 10 { with } else { d };
    new += 10 * b;

    let d = input % 10;
    input = input / 10;
    let b = if d == rep && orig >= 100 { with } else { d };
    new += 100 * b;

    let d = input;
    let b = if d == rep && orig >= 1000 { with } else { d };
    new += 1000 * b;

    if new > 9999 {
        unsafe { unreachable_unchecked() };
    }

    new
}

fn apply_btn(btn: &Button, mut input: u32) -> u32 {
    if input > 9999 {
        unsafe { unreachable_unchecked() };
    }

    use Button::*;
    let new = match btn {
        Apnd(x) => input * 10 + x,
        Mul(x) => {
            let new = input * x;

            new
        }
        Div(x) => {
            let new = input / x;

            if new > 9999 {
                unsafe { unreachable_unchecked() };
            }

            new
        }
        Rep(x, y) => {
            if input < 10 {
                return if input == *x { *y } else { input };
            }

            unrolled_rep(input, *x, *y)
        }
        Oct => {
            let mut new = 0;
            let mut mul = 1;
            while input > 0 {
                let d = input.rem_euclid(8);
                input = input.div_euclid(8);

                new += mul * d;
                mul *= 10;
            }

            new
        }
        Bksp => {
            let new = input / 10;

            if new > 9999 {
                unsafe { unreachable_unchecked() };
            }

            new
        }
        End => input,
    };

    let ret = if new <= 9999 { new } else { input };

    if ret > 9999 {
        unsafe { unreachable_unchecked() };
    }

    ret
}

#[cfg(test)]
mod tests {
    use criterion as _;

    use super::*;

    #[test]
    fn buttons() {
        assert_eq!(apply_btn(&Button::Apnd(3), 12), 123);
        assert_eq!(apply_btn(&Button::Apnd(3), 0), 3);
        assert_eq!(apply_btn(&Button::Apnd(3), 3), 33);

        assert_eq!(apply_btn(&Button::Mul(3), 12), 36);
        assert_eq!(apply_btn(&Button::Mul(11), 0), 0);
        assert_eq!(apply_btn(&Button::Mul(11), 123), 1353);

        assert_eq!(apply_btn(&Button::Div(3), 12), 4);
        assert_eq!(apply_btn(&Button::Div(7), 118), 16);
        assert_eq!(apply_btn(&Button::Div(7), 16), 2);

        assert_eq!(apply_btn(&Button::Rep(3, 4), 313), 414);
        assert_eq!(apply_btn(&Button::Rep(1, 8), 101), 808);
        assert_eq!(apply_btn(&Button::Rep(1, 8), 0), 0);
        assert_eq!(apply_btn(&Button::Rep(0, 8), 0), 8);

        assert_eq!(apply_btn(&Button::Oct, 123), 173);
        assert_eq!(apply_btn(&Button::Oct, 173), 255);
        assert_eq!(apply_btn(&Button::Oct, 0), 0);
        assert_eq!(apply_btn(&Button::Oct, 1), 1);

        assert_eq!(apply_btn(&Button::Bksp, 26), 2);
        assert_eq!(apply_btn(&Button::Bksp, 2), 0);
        assert_eq!(apply_btn(&Button::Bksp, 0), 0);
    }
}
