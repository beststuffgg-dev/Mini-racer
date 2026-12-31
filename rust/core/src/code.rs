//! Short codes that name a stage, to share and type in.

use crate::ground::Season;

/// Stages are numbered from 1 to this.
pub const LAST_SEED: u32 = 9999;
/// No I, L, O or U, which are easily misread.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const LENGTH: usize = 5;
/// Bits for the seed and the season. What comes above them stays 0, and is
/// there for kinds of race that do not exist yet.
const SEED_BITS: u32 = 14;
const VALUE_BITS: u32 = 19;
const CHECK_BITS: u32 = 6;
/// An odd number, so that multiplying by it can be undone. It keeps codes of
/// neighbouring stages from looking alike.
const SCRAMBLE: u32 = 0x3_5A2D;

/// Catches mistyped codes, 63 times out of 64.
fn check(value: u32) -> u32 {
    (value.wrapping_mul(0x9E37_79B1)) >> (32 - CHECK_BITS)
}

fn unscramble(value: u32) -> u32 {
    // Newton's method for the inverse of an odd number among powers of two.
    let inverse = (0..5).fold(SCRAMBLE, |x, _| {
        x.wrapping_mul(2u32.wrapping_sub(SCRAMBLE.wrapping_mul(x)))
    });
    value.wrapping_mul(inverse) & ((1 << VALUE_BITS) - 1)
}

pub fn encode(seed: u32, season: Season) -> String {
    let value = seed | (season as u32) << SEED_BITS;
    let mixed = value.wrapping_mul(SCRAMBLE) & ((1 << VALUE_BITS) - 1);
    let all = mixed << CHECK_BITS | check(value);
    (0..LENGTH)
        .rev()
        .map(|i| char::from(LETTERS[(all >> (5 * i) & 31) as usize]))
        .collect()
}

/// Reads a code in capitals or not, with or without spaces and dashes.
pub fn decode(text: &str) -> Option<(u32, Season)> {
    let mut all = 0;
    let mut count = 0;
    for letter in text.chars().filter(|c| !c.is_whitespace() && *c != '-') {
        let letter = match letter.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        };
        let digit = LETTERS.iter().position(|l| char::from(*l) == letter)?;
        count += 1;
        if count > LENGTH {
            return None;
        }
        all = all << 5 | digit as u32;
    }
    let value = unscramble(all >> CHECK_BITS);
    let season = Season::ALL.get((value >> SEED_BITS) as usize)?;
    let seed = value & ((1 << SEED_BITS) - 1);
    let whole = count == LENGTH && check(value) == all & ((1 << CHECK_BITS) - 1);
    (whole && (1..=LAST_SEED).contains(&seed)).then_some((seed, *season))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_has_a_code_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for seed in 1..=LAST_SEED {
            for season in Season::ALL {
                let code = encode(seed, season);
                assert_eq!(decode(&code), Some((seed, season)), "{code}");
                assert!(seen.insert(code));
            }
        }
    }

    #[test]
    fn forgives_style_but_not_mistakes() {
        let code = encode(427, Season::Autumn);
        println!("{code}");
        let sloppy = format!(" {}-{} ", &code[..2], &code[2..]).to_lowercase();
        assert_eq!(decode(&sloppy), Some((427, Season::Autumn)));
        assert_eq!(decode(""), None);
        assert_eq!(decode(&code[1..]), None);
        assert_eq!(decode("hello there"), None);
        // One wrong letter is nearly always noticed.
        let wrong = (0..LENGTH)
            .flat_map(|at| LETTERS.iter().map(move |l| (at, char::from(*l))))
            .filter(|(at, l)| {
                let mut letters: Vec<char> = code.chars().collect();
                letters[*at] = *l;
                let changed: String = letters.into_iter().collect();
                changed != code && decode(&changed).is_some()
            })
            .count();
        assert!(wrong <= 5, "{wrong} mistakes passed");
    }
}
