#![allow(nonstandard_style)]

use core::mem::MaybeUninit;

pub mod p1;
pub mod p2;
pub mod sweep;

const U: u8 = 1 << 0;
const D: u8 = 1 << 1;
const R: u8 = 1 << 2;
const L: u8 = 1 << 3;
const DONE: u8 = 0xFF;

const fn build_byte_to_mask() -> [u8; 256] {
    let mut t = [0u8; 256];
    t[b'|' as usize] = U | D;
    t[b'-' as usize] = R | L;
    t[b'F' as usize] = R | D;
    t[b'7' as usize] = L | D;
    t[b'L' as usize] = R | U;
    t[b'J' as usize] = L | U;
    t[b'#' as usize] = DONE;
    t
}

/// Maps packed cell state `(blocked << 4) | forced` to its deduced 4-bit pipe mask,
/// or `0` if not yet deducible (or already `DONE`).
const fn build_resolve_lut() -> [u8; 256] {
    let mut t = [0u8; 256];
    let mut s = 0usize;
    while s < 255 {
        let forced = (s as u8) & 0x0F;
        let blocked = (s as u8) >> 4;
        if forced.count_ones() == 2 {
            t[s] = forced;
        } else if blocked.count_ones() == 2 {
            t[s] = (!blocked) & 0x0F;
        }
        s += 1;
    }
    t
}

const fn build_mstime_lut() -> [u64; 16] {
    let mut t = [0u64; 16];
    t[(U | D) as usize] = 2; // |
    t[(R | L) as usize] = 3; // -
    t[(R | D) as usize] = 5; // F
    t[(L | D) as usize] = 7; // 7
    t[(R | U) as usize] = 11; // L
    t[(L | U) as usize] = 13; // J
    t
}

static BYTE_TO_MASK: [u8; 256] = build_byte_to_mask();
static RESOLVE_LUT: [u8; 256] = build_resolve_lut();
static MSTIME: [u64; 16] = build_mstime_lut();

#[inline(always)]
fn byte_to_mask<const USE_LUT: bool>(b: u8) -> u8 {
    if USE_LUT {
        BYTE_TO_MASK[b as usize]
    } else {
        match b {
            b'|' => U | D,
            b'-' => R | L,
            b'F' => R | D,
            b'7' => L | D,
            b'L' => R | U,
            b'J' => L | U,
            b'#' => DONE,
            _ => 0,
        }
    }
}

#[inline(always)]
fn resolve_state<const USE_LUT: bool>(s: u8) -> u8 {
    if USE_LUT {
        RESOLVE_LUT[s as usize]
    } else {
        if s == DONE {
            return 0;
        }
        let forced = s & 0x0F;
        if forced.count_ones() == 2 {
            return forced;
        }
        let blocked = s >> 4;
        if blocked.count_ones() == 2 {
            return (!blocked) & 0x0F;
        }
        0
    }
}

#[inline(always)]
fn mstime<const USE_LUT: bool>(shape: u8) -> u64 {
    if USE_LUT {
        MSTIME[shape as usize]
    } else {
        const VERT: u8 = U | D;
        const HORIZ: u8 = R | L;
        const F_SHAPE: u8 = R | D;
        const SEVEN: u8 = L | D;
        const L_SHAPE: u8 = R | U;
        const J_SHAPE: u8 = L | U;
        match shape {
            VERT => 2,
            HORIZ => 3,
            F_SHAPE => 5,
            SEVEN => 7,
            L_SHAPE => 11,
            J_SHAPE => 13,
            _ => 0,
        }
    }
}

#[inline(always)]
unsafe fn apply_bit<const PUSH: bool, const USE_LUT: bool>(
    state: &mut [u8],
    stack: &mut [MaybeUninit<u16>],
    top: &mut usize,
    idx: usize,
    bit: u8,
) {
    let slot = unsafe { state.get_unchecked_mut(idx) };
    let old = *slot;
    // DONE is 0xFF: `old | bit` leaves it unchanged and it never resolves, so no early return.
    let new = old | bit;
    *slot = new;
    if PUSH {
        let push = (resolve_state::<USE_LUT>(old) == 0) & (resolve_state::<USE_LUT>(new) != 0);
        unsafe {
            stack.get_unchecked_mut(*top).write(idx as u16);
        }
        *top += push as usize;
    }
}

#[inline(always)]
unsafe fn block_pair<const PUSH: bool, const USE_LUT: bool>(
    state: &mut [u8],
    stack: &mut [MaybeUninit<u16>],
    top: &mut usize,
    eu: usize,
    ev: usize,
    stride: usize,
) {
    let d = eu.abs_diff(ev);
    if d == 1 {
        let (left, right) = if eu < ev { (eu, ev) } else { (ev, eu) };
        unsafe {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, left, R << 4);
            apply_bit::<PUSH, USE_LUT>(state, stack, top, right, L << 4);
        }
    } else if d == stride {
        let (up, down) = if eu < ev { (eu, ev) } else { (ev, eu) };
        unsafe {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, up, D << 4);
            apply_bit::<PUSH, USE_LUT>(state, stack, top, down, U << 4);
        }
    }
}

#[inline(always)]
unsafe fn merge_edge<const CHECK_SUBLOOP: bool, const USE_LUT: bool>(
    state: &mut [u8],
    chains: &mut [MaybeUninit<u32>],
    stack: &mut [MaybeUninit<u16>],
    top: &mut usize,
    u: usize,
    v: usize,
    stride: usize,
    total_pipes: u16,
) {
    let cu = unsafe { chains.get_unchecked(u).assume_init() };
    let eu = (cu & 0xFFFF) as usize;
    if eu == v {
        return;
    }
    let cv = unsafe { chains.get_unchecked(v).assume_init() };
    let ev = (cv & 0xFFFF) as usize;
    let new_len = (cu >> 16) + (cv >> 16);
    let len_hi = new_len << 16;
    unsafe {
        chains.get_unchecked_mut(eu).write(len_hi | (ev as u32));
        chains.get_unchecked_mut(ev).write(len_hi | (eu as u32));
    }
    if CHECK_SUBLOOP
        && (new_len as u16) < total_pipes
        && unsafe { *state.get_unchecked(eu) != DONE && *state.get_unchecked(ev) != DONE }
    {
        unsafe {
            block_pair::<true, USE_LUT>(state, stack, top, eu, ev, stride);
        }
    }
}

#[inline(always)]
unsafe fn propagate_shape<
    const NONLOCAL: bool,
    const PUSH: bool,
    const CHECK_SUBLOOP: bool,
    const USE_LUT: bool,
>(
    state: &mut [u8],
    chains: &mut [MaybeUninit<u32>],
    stack: &mut [MaybeUninit<u16>],
    top: &mut usize,
    idx: usize,
    shape: u8,
    stride: usize,
    total_pipes: u16,
) {
    unsafe {
        *state.get_unchecked_mut(idx) = DONE;

        let up = idx - stride;
        let down = idx + stride;
        let right = idx + 1;
        let left = idx - 1;

        if shape & U != 0 {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, up, D);
            if NONLOCAL && *state.get_unchecked(up) != DONE {
                merge_edge::<CHECK_SUBLOOP, USE_LUT>(
                    state, chains, stack, top, idx, up, stride, total_pipes,
                );
            }
        } else {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, up, D << 4);
        }

        if shape & D != 0 {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, down, U);
            if NONLOCAL && *state.get_unchecked(down) != DONE {
                merge_edge::<CHECK_SUBLOOP, USE_LUT>(
                    state, chains, stack, top, idx, down, stride, total_pipes,
                );
            }
        } else {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, down, U << 4);
        }

        if shape & R != 0 {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, right, L);
            if NONLOCAL && *state.get_unchecked(right) != DONE {
                merge_edge::<CHECK_SUBLOOP, USE_LUT>(
                    state, chains, stack, top, idx, right, stride, total_pipes,
                );
            }
        } else {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, right, L << 4);
        }

        if shape & L != 0 {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, left, R);
            if NONLOCAL && *state.get_unchecked(left) != DONE {
                merge_edge::<CHECK_SUBLOOP, USE_LUT>(
                    state, chains, stack, top, idx, left, stride, total_pipes,
                );
            }
        } else {
            apply_bit::<PUSH, USE_LUT>(state, stack, top, left, R << 4);
        }
    }
}

#[inline(always)]
fn solve_with_buffers<const NONLOCAL: bool, const USE_LUT: bool>(
    bytes: &[u8],
    cols: usize,
    rows: usize,
    stride: usize,
    state: &mut [u8],
    chains: &mut [MaybeUninit<u32>],
    stack: &mut [MaybeUninit<u16>],
) -> u64 {
    let total_cells = stride * (rows + 2);

    // Mark 1-cell border ring as DONE and block inward edges on border-adjacent cells
    state[..stride].fill(DONE);
    state[total_cells - stride..total_cells].fill(DONE);
    for y in 1..=rows {
        let row_start = y * stride;
        unsafe {
            *state.get_unchecked_mut(row_start) = DONE;
            *state.get_unchecked_mut(row_start + cols + 1) = DONE;
        }
    }
    for x in 1..=cols {
        unsafe {
            *state.get_unchecked_mut(stride + x) |= U << 4;
            *state.get_unchecked_mut(rows * stride + x) |= D << 4;
        }
    }
    for y in 1..=rows {
        let row_start = y * stride;
        unsafe {
            *state.get_unchecked_mut(row_start + 1) |= L << 4;
            *state.get_unchecked_mut(row_start + cols) |= R << 4;
        }
    }

    if NONLOCAL {
        for i in 0..total_cells {
            unsafe {
                chains.get_unchecked_mut(i).write((1u32 << 16) | (i as u32));
            }
        }
    }

    let mut ans: u64 = 0;
    let mut total_pipes: u16 = 0;
    let mut top: usize = 0;

    // Single-pass parse directly from input bytes
    let mut off = 0usize;
    for y in 0..rows {
        let row_base = (y + 1) * stride + 1;
        for x in 0..cols {
            let b = unsafe { *bytes.get_unchecked(off + x) };
            let mask = byte_to_mask::<USE_LUT>(b);
            let idx = row_base + x;
            if mask == DONE {
                unsafe {
                    *state.get_unchecked_mut(idx) = DONE;
                    apply_bit::<false, USE_LUT>(state, stack, &mut top, idx - stride, D << 4);
                    apply_bit::<false, USE_LUT>(state, stack, &mut top, idx + stride, U << 4);
                    apply_bit::<false, USE_LUT>(state, stack, &mut top, idx + 1, L << 4);
                    apply_bit::<false, USE_LUT>(state, stack, &mut top, idx - 1, R << 4);
                }
            } else {
                total_pipes += 1;
                if mask != 0 {
                    ans += mstime::<USE_LUT>(mask) * (1 + (x as u64) * 1000 + (y as u64));
                    unsafe {
                        propagate_shape::<NONLOCAL, false, false, USE_LUT>(
                            state, chains, stack, &mut top, idx, mask, stride, 0,
                        );
                    }
                }
            }
        }
        off += cols + 1;
        if off < bytes.len() && bytes[off - 1] == b'\r' {
            off += 1;
        }
    }

    // Seed initial premature-subloop blocks (if any chains already have adjacent '.' ends)
    if NONLOCAL {
        for y in 0..rows {
            let row_base = (y + 1) * stride + 1;
            for x in 0..cols {
                let idx = row_base + x;
                unsafe {
                    if *state.get_unchecked(idx) != DONE {
                        let c = chains.get_unchecked(idx).assume_init();
                        let ev = (c & 0xFFFF) as usize;
                        if ev > idx && (c >> 16) < total_pipes as u32 {
                            block_pair::<false, USE_LUT>(state, stack, &mut top, idx, ev, stride);
                        }
                    }
                }
            }
        }
    }

    // Seed worklist with all initially deducible '.' cells
    for y in 0..rows {
        let row_base = (y + 1) * stride + 1;
        for x in 0..cols {
            let idx = row_base + x;
            let s = unsafe { *state.get_unchecked(idx) };
            if resolve_state::<USE_LUT>(s) != 0 {
                unsafe {
                    stack.get_unchecked_mut(top).write(idx as u16);
                }
                top += 1;
            }
        }
    }

    // Worklist propagation: O(R * C)
    while top > 0 {
        top -= 1;
        let idx = unsafe { stack.get_unchecked(top).assume_init() } as usize;
        let s = unsafe { *state.get_unchecked(idx) };
        let shape = resolve_state::<USE_LUT>(s);
        if shape == 0 {
            continue;
        }
        let x = (idx % stride - 1) as u64;
        let y = (idx / stride - 1) as u64;
        ans += mstime::<USE_LUT>(shape) * (1 + x * 1000 + y);
        unsafe {
            propagate_shape::<NONLOCAL, true, true, USE_LUT>(
                state,
                chains,
                stack,
                &mut top,
                idx,
                shape,
                stride,
                total_pipes,
            );
        }
    }

    ans
}

fn solve_fixed<
    const NONLOCAL: bool,
    const USE_LUT: bool,
    const COLS: usize,
    const ROWS: usize,
>(
    bytes: &[u8],
) -> u64 {
    const { assert!((COLS + 2) * (ROWS + 2) <= u16::MAX as usize) };
    let stride = COLS + 2;
    let total = stride * (ROWS + 2);
    let mut state = [0u8; 142 * 142];
    let mut stack = [MaybeUninit::<u16>::uninit(); 142 * 142];
    let mut chains = [MaybeUninit::<u32>::uninit(); 142 * 142];
    let chains = if NONLOCAL {
        &mut chains[..total]
    } else {
        &mut []
    };
    solve_with_buffers::<NONLOCAL, USE_LUT>(
        bytes,
        COLS,
        ROWS,
        stride,
        &mut state[..total],
        chains,
        &mut stack[..total],
    )
}

pub fn solve_cfg<const NONLOCAL: bool, const USE_LUT: bool>(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let cols = bytes.iter().position(|&b| b == b'\n').unwrap_or(bytes.len());
    let rows = (bytes.len() + 1) / (cols + 1);

    if cols == 140 && rows == 140 {
        return solve_fixed::<NONLOCAL, USE_LUT, 140, 140>(bytes);
    }

    let stride = cols + 2;
    let total = stride * (rows + 2);
    let mut state = vec![0u8; total];
    let mut stack = vec![MaybeUninit::uninit(); total];
    let mut chains = if NONLOCAL {
        vec![MaybeUninit::uninit(); total]
    } else {
        vec![]
    };
    solve_with_buffers::<NONLOCAL, USE_LUT>(
        bytes,
        cols,
        rows,
        stride,
        &mut state,
        &mut chains,
        &mut stack,
    )
}

pub fn solve<const NONLOCAL: bool>(input: &str) -> u64 {
    solve_cfg::<NONLOCAL, true>(input)
}

#[cfg(test)]
mod tests {
    use criterion as _;
}
