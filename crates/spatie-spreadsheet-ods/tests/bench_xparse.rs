use nom::combinator::opt;
use nom::error::{Error as TokenizerError, ErrorKind};
use nom::{AsBytes, AsChar, Parser};
use std::hint::black_box;
use std::str::from_utf8_unchecked;
use std::time::Instant;

#[allow(dead_code)]
// #[test]
fn test_token() {
    let data: [&[u8]; 14] = [
        b"11929".as_bytes(),
        b"66000".as_bytes(),
        b"1".as_bytes(),
        b"11".as_bytes(),
        b"111".as_bytes(),
        b"1111".as_bytes(),
        b"11111".as_bytes(),
        b"-11111".as_bytes(),
        b"-1111".as_bytes(),
        b"-111".as_bytes(),
        b"-11".as_bytes(),
        b"-1".as_bytes(),
        b"AAA".as_bytes(),
        b"-AAA".as_bytes(),
    ];

    let n = 100_000;

    let tt = Instant::now();
    for _ in 0..n {
        for t in data {
            let _ = black_box(token_i16(t.as_bytes()));
        }
    }
    println!("v {:?}", Instant::now().duration_since(tt) / n);

    let tt = Instant::now();
    for _ in 0..n {
        for t in data {
            let _ = black_box(token_i16x(t.as_bytes()));
        }
    }
    println!("vx {:?}", Instant::now().duration_since(tt) / n);

    let tt = Instant::now();
    for _ in 0..n {
        for t in data {
            let _ = black_box(token_i16(t.as_bytes()));
        }
    }
    println!("v {:?}", Instant::now().duration_since(tt) / n);

    let tt = Instant::now();
    for _ in 0..n {
        for t in data {
            let _ = black_box(token_i16x(t.as_bytes()));
        }
    }
    println!("vx {:?}", Instant::now().duration_since(tt) / n);
}

// #[cfg(debug_assertions)]
// pub(crate) type KSpan<'s> = TrackSpan<'s, ACode, &'s [u8]>;
// #[cfg(not(debug_assertions))]
pub(crate) type KSpan<'s> = &'s [u8];
// pub(crate) type KParserResult<'s, O> = ParserResult<ACode, KSpan<'s>, O>;
pub(crate) type KTokenizerResult<'s, O> = nom::IResult<KSpan<'s>, O>;
// pub(crate) type KParserError<'s> = ParserError<ACode, KSpan<'s>>;
pub(crate) type KTokenizerError<'s> = TokenizerError<KSpan<'s>>;

pub fn token_i16(input: &[u8]) -> KTokenizerResult<'_, i16> {
    let mut it = input.iter();
    match it.next() {
        Some(b'-') => {}
        Some(v) if v.is_dec_digit() => {}
        _ => {
            return Err(nom::Err::Error(KTokenizerError::new(
                input,
                ErrorKind::Digit,
            )));
        }
    }
    for b in it {
        if !b.is_dec_digit() {
            return Err(nom::Err::Error(KTokenizerError::new(
                input,
                ErrorKind::Digit,
            )));
        }
    }

    let result = match unsafe { from_utf8_unchecked(input) }.parse::<i16>() {
        Ok(result) => result,
        Err(_) => {
            return Err(nom::Err::Error(KTokenizerError::new(
                input,
                ErrorKind::Digit,
            )));
        }
    };

    Ok((input, result))
}

pub fn token_i16x(input: &[u8]) -> KTokenizerResult<'_, i16> {
    let _ = opt(byte(b'-')).and(all_digits).parse(input)?;

    let result = match unsafe { from_utf8_unchecked(input) }.parse::<i16>() {
        Ok(result) => result,
        Err(_) => {
            return Err(nom::Err::Error(KTokenizerError::new(
                input,
                ErrorKind::Digit,
            )));
        }
    };

    Ok((input, result))
}

#[inline(always)]
pub fn all_digits(input: &[u8]) -> KTokenizerResult<'_, ()> {
    for c in input {
        if !c.is_dec_digit() {
            return Err(nom::Err::Error(KTokenizerError::new(
                input,
                ErrorKind::Digit,
            )));
        }
    }
    Ok((&input[input.len()..], ()))
}

#[inline(always)]
pub(crate) fn byte(c: u8) -> impl Fn(&[u8]) -> KTokenizerResult<'_, ()> {
    move |i: &[u8]| {
        if !i.is_empty() && i[0] == c {
            Ok((&i[1..], ()))
        } else {
            Err(nom::Err::Error(KTokenizerError::new(i, ErrorKind::Tag)))
        }
    }
}
