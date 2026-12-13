// AVX2 parsing + 0xFF-sentinel AVX2 bottom-3 scan

#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::*;

#[repr(C, align(32))]
struct AlignedCounts([u8; 1024]);

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn bottom3_avx2(counts: &mut [u8; 1024]) -> u32 {
    unsafe {
        let mut prod = 1u32;
        let mut rem = 3usize;
        let ptr = counts.as_ptr();

        while rem > 0 {
            // 3-digit numbers live in 100..=999, so skip chunks 0..3 (0..96)
            let mut m0 = _mm256_set1_epi8(-1);
            let mut m1 = _mm256_set1_epi8(-1);
            let mut m2 = _mm256_set1_epi8(-1);
            let mut m3 = _mm256_set1_epi8(-1);

            let mut off = 96usize;
            while off < 992 {
                m0 = _mm256_min_epu8(m0, _mm256_load_si256(ptr.add(off) as *const __m256i));
                m1 = _mm256_min_epu8(m1, _mm256_load_si256(ptr.add(off + 32) as *const __m256i));
                m2 = _mm256_min_epu8(m2, _mm256_load_si256(ptr.add(off + 64) as *const __m256i));
                m3 = _mm256_min_epu8(m3, _mm256_load_si256(ptr.add(off + 96) as *const __m256i));
                off += 128;
            }
            m0 = _mm256_min_epu8(m0, _mm256_load_si256(ptr.add(992) as *const __m256i));

            let mut m = _mm256_min_epu8(_mm256_min_epu8(m0, m1), _mm256_min_epu8(m2, m3));
            let hi128 = _mm256_permute2x128_si256::<0x01>(m, m);
            m = _mm256_min_epu8(m, hi128);
            m = _mm256_min_epu8(m, _mm256_shuffle_epi32::<0b01_00_11_10>(m));
            m = _mm256_min_epu8(m, _mm256_shuffle_epi32::<0b10_11_00_01>(m));
            m = _mm256_min_epu8(m, _mm256_shufflelo_epi16::<0b10_11_00_01>(m));
            m = _mm256_min_epu8(m, _mm256_srli_epi16::<8>(m));
            let min_v = _mm256_set1_epi8(_mm256_extract_epi8::<0>(m) as i8);

            let mut off = 96usize;
            while off < 1024 {
                let v = _mm256_load_si256(ptr.add(off) as *const __m256i);
                let mut mask = _mm256_movemask_epi8(_mm256_cmpeq_epi8(v, min_v)) as u32;
                while mask != 0 {
                    let idx = off + mask.trailing_zeros() as usize;
                    mask &= mask - 1;
                    *counts.get_unchecked_mut(idx) = 0xFF;
                    prod *= idx as u32;
                    rem -= 1;
                    if rem == 0 {
                        return prod;
                    }
                }
                off += 32;
            }
        }
        prod
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn part2_avx2(bytes: &[u8]) -> u32 {
    unsafe {
        // Unseen entries stay 0xFF (255); first occurrence wraps to 0, second to 1, etc.
        // That lets `_mm256_min_epu8` find the minimum non-zero count directly without masking 0s.
        let mut aligned = AlignedCounts([0xFFu8; 1024]);
        let counts = &mut aligned.0;

        let mask_0f = _mm256_set1_epi8(0x0F);
        let mul_digits = _mm256_setr_epi8(
            100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1,
            0, 100, 10, 1, 0, 100, 10, 1, 0,
        );
        let ones_16 = _mm256_set1_epi16(1);

        let mut ptr = bytes.as_ptr();
        let end32 = ptr.add(bytes.len() & !31);
        while ptr < end32 {
            let raw = _mm256_loadu_si256(ptr as *const __m256i);
            ptr = ptr.add(32);

            let digs = _mm256_and_si256(raw, mask_0f);
            let t = _mm256_maddubs_epi16(digs, mul_digits);
            let idx = _mm256_madd_epi16(t, ones_16);

            let lo = _mm256_castsi256_si128(idx);
            let hi = _mm256_extracti128_si256::<1>(idx);
            let a = _mm_cvtsi128_si64(lo) as u64;
            let b = _mm_extract_epi64::<1>(lo) as u64;
            let c = _mm_cvtsi128_si64(hi) as u64;
            let d = _mm_extract_epi64::<1>(hi) as u64;

            let p = counts.get_unchecked_mut((a as u32) as usize);
            *p = p.wrapping_add(1);
            let p = counts.get_unchecked_mut((a >> 32) as usize);
            *p = p.wrapping_add(1);
            let p = counts.get_unchecked_mut((b as u32) as usize);
            *p = p.wrapping_add(1);
            let p = counts.get_unchecked_mut((b >> 32) as usize);
            *p = p.wrapping_add(1);
            let p = counts.get_unchecked_mut((c as u32) as usize);
            *p = p.wrapping_add(1);
            let p = counts.get_unchecked_mut((c >> 32) as usize);
            *p = p.wrapping_add(1);
            let p = counts.get_unchecked_mut((d as u32) as usize);
            *p = p.wrapping_add(1);
            let p = counts.get_unchecked_mut((d >> 32) as usize);
            *p = p.wrapping_add(1);
        }

        let end = bytes.as_ptr().add(bytes.len());
        while ptr.add(3) <= end {
            let x = (*ptr - b'0') as usize * 100
                + (*ptr.add(1) - b'0') as usize * 10
                + (*ptr.add(2) - b'0') as usize;
            let p = counts.get_unchecked_mut(x);
            *p = p.wrapping_add(1);
            ptr = ptr.add(4);
        }

        bottom3_avx2(counts)
    }
}

#[inline]
fn part2_non_avx(input: &str) -> u32 {
    let mut counts = [0xFFu8; 1000];
    for line in input.as_bytes().chunks_exact(4) {
        unsafe {
            let x = (line.get_unchecked(0) - b'0') as usize * 100
                + (line.get_unchecked(1) - b'0') as usize * 10
                + (line.get_unchecked(2) - b'0') as usize;
            let c = counts.get_unchecked_mut(x);
            *c = c.wrapping_add(1);
        }
    }

    let (mut firstc, mut firstx) = (u8::MAX, 0usize);
    let (mut secondc, mut secondx) = (u8::MAX, 0usize);
    let (mut thirdc, mut thirdx) = (u8::MAX, 0usize);
    for (x, &c) in counts.iter().enumerate() {
        if c < thirdc {
            if c < firstc {
                thirdx = secondx;
                thirdc = secondc;
                secondx = firstx;
                secondc = firstc;
                firstx = x;
                firstc = c;
            } else if c < secondc {
                thirdx = secondx;
                thirdc = secondc;
                secondx = x;
                secondc = c;
            } else {
                thirdx = x;
                thirdc = c;
            }
        }
    }

    (firstx as u32) * (secondx as u32) * (thirdx as u32)
}

pub fn part2(input: &str) -> u32 {
    #[cfg(target_arch = "x86_64")]
    {
        return unsafe { part2_avx2(input.as_bytes()) };
    }

    #[cfg(not(target_arch = "x86_64"))]
    {
        return part2_nonv_avx(input);
    }
}
