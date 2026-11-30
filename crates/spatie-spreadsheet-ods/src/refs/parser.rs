use crate::error::{AsStatic, Code, ParseError as TokenizerError};
use crate::refs::parser::parser::{parse_col, parse_iri, parse_row, parse_sheet_name};
use crate::refs::parser::tokens::colon;
use crate::{CellRange, CellRef, ColRange, RowRange};
use CRCode::*;
use nom::Parser;
use nom::character::complete::multispace1;
use nom::combinator::all_consuming;
use nom::multi::separated_list0;
use std::fmt::{Display, Formatter};

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CRCode {
    CRNomError,

    CRCellRange,
    CRColRange,
    CRRowRange,
    CRCellRef,

    CRCol,
    CRColInteger,
    CRColon,
    CRDollar,
    CRDot,
    CRHash,
    CRRow,
    CRRowInteger,
    CRSingleQuoteEnd,
    CRSingleQuoteStart,
    CRString,
    CRUnquotedName,
}

impl AsStatic<str> for CRCode {
    fn as_static(&self) -> &'static str {
        match self {
            CRNomError => "NomError",
            CRCellRange => "CellRange",
            CRColRange => "ColRange",
            CRRowRange => "RowRange",
            CRCellRef => "CellRef",
            CRCol => "Col",
            CRColInteger => "ColInteger",
            CRColon => "Colon",
            CRDollar => "Dollar",
            CRDot => "Dot",
            CRHash => "Hash",
            CRRow => "Row",
            CRRowInteger => "RowInteger",
            CRSingleQuoteEnd => "SingleQuoteEnd",
            CRSingleQuoteStart => "SingleQuoteStart",
            CRString => "String",
            CRUnquotedName => "UnquotedName",
        }
    }
}

impl Display for CRCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let str = match self {
            CRNomError => "Nom",
            CRCellRange => "cell-range",
            CRColRange => "col-range",
            CRRowRange => "row-range",
            CRCellRef => "cell-ref",
            CRCol => "col",
            CRColInteger => "col int",
            CRColon => ":",
            CRDollar => "$",
            CRDot => ".",
            CRHash => "#",
            CRRow => "row",
            CRRowInteger => "row int",
            CRSingleQuoteEnd => "' start",
            CRSingleQuoteStart => "' end",
            CRString => "str",
            CRUnquotedName => "unquoted",
        };
        write!(f, "{}", str)
    }
}

impl Code for CRCode {
    const NOM_ERROR: Self = Self::CRNomError;
}

pub(crate) type KSpan<'s> = &'s str;
pub(crate) type KTokenizerResult<'s, O> =
    nom::IResult<KSpan<'s>, O, TokenizerError<CRCode, KSpan<'s>>>;
pub(crate) type KTokenizerError<'s> = TokenizerError<CRCode, KSpan<'s>>;

fn with_code<'s, O>(
    code: CRCode,
    mut parser: impl Parser<KSpan<'s>, Output = O, Error = KTokenizerError<'s>>,
) -> impl Parser<KSpan<'s>, Output = O, Error = KTokenizerError<'s>> {
    move |input| {
        parser
            .parse(input)
            .map_err(|error| error.map(|error| KTokenizerError::new(code, error.span)))
    }
}

pub(crate) fn parse_cell_ref(input: KSpan<'_>) -> KTokenizerResult<'_, CellRef> {
    let (rest, (iri, table, (abs_col, col), (abs_row, row))) = all_consuming((
        parse_iri, //
        parse_sheet_name,
        parse_col,
        parse_row,
    ))
    .parse(input)?;

    Ok((
        rest,
        CellRef::new_all(iri, table, abs_row, row, abs_col, col),
    ))
}

pub(crate) fn parse_cell_range_list(
    input: KSpan<'_>,
) -> KTokenizerResult<'_, Option<Vec<CellRange>>> {
    let (rest, vec) = separated_list0(multispace1, parse_cell_range).parse(input)?;

    if vec.is_empty() {
        Ok((rest, None))
    } else {
        Ok((rest, Some(vec)))
    }
}

pub(crate) fn parse_cell_range(input: KSpan<'_>) -> KTokenizerResult<'_, CellRange> {
    let (
        rest,
        (
            iri,
            table,
            (abs_col, col),
            (abs_row, row),
            _,
            to_table,
            (abs_to_col, to_col),
            (abs_to_row, to_row),
        ),
    ) = (
        parse_iri,
        parse_sheet_name,
        parse_col,
        parse_row,
        colon,
        parse_sheet_name,
        parse_col,
        parse_row,
    )
        .parse(input)?;

    Ok((
        rest,
        CellRange::new_all(
            iri, table, abs_row, row, abs_col, col, to_table, abs_to_row, to_row, abs_to_col,
            to_col,
        ),
    ))
}

pub(crate) fn parse_col_range(input: KSpan<'_>) -> KTokenizerResult<'_, ColRange> {
    let (rest, (iri, table, (abs_col, col), _, to_table, (abs_to_col, to_col))) = (
        parse_iri,
        parse_sheet_name,
        parse_col,
        colon,
        parse_sheet_name,
        parse_col,
    )
        .parse(input)?;

    Ok((
        rest,
        ColRange::new_all(iri, table, abs_col, col, to_table, abs_to_col, to_col),
    ))
}

pub(crate) fn parse_row_range(input: KSpan<'_>) -> KTokenizerResult<'_, RowRange> {
    let (rest, (iri, table, (abs_row, row), _, to_table, (abs_to_row, to_row))) = (
        parse_iri,
        parse_sheet_name,
        parse_row,
        colon,
        parse_sheet_name,
        parse_row,
    )
        .parse(input)?;

    Ok((
        rest,
        RowRange::new_all(iri, table, abs_row, row, to_table, abs_to_row, to_row),
    ))
}

mod conv {
    use crate::refs::parser::KSpan;
    use std::error::Error;
    use std::fmt::{Display, Formatter};
    use std::num::IntErrorKind;
    use std::str::FromStr;

    /// Replaces two single quotes (') with a single on.
    /// Strips one leading and one trailing quote.
    pub(crate) fn unquote_single(i: KSpan<'_>) -> String {
        let i = match i.strip_prefix('\'') {
            None => i,
            Some(s) => s,
        };
        let i = match i.strip_suffix('\'') {
            None => i,
            Some(s) => s,
        };

        i.replace("''", "'")
    }

    /// Parse a bool if a '$' exists.
    pub(crate) fn try_bool_from_abs_flag(i: Option<KSpan<'_>>) -> bool {
        if let Some(i) = i { i == "$" } else { false }
    }

    /// Error for try_u32_from_rowname.
    #[allow(variant_size_differences)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) enum ParseRownameError {
        /// Value being parsed is empty.
        ///
        /// This variant will be constructed when parsing an empty string.
        Empty,
        /// Contains an invalid digit in its Context.
        ///
        /// Among other causes, this variant will be constructed when parsing a string that
        /// contains a non-ASCII char.
        ///
        /// This variant is also constructed when a `+` or `-` is misplaced within a string
        /// either on its own or in the middle of a number.
        InvalidDigit,
        /// Integer is too large to store in target integer type.
        PosOverflow,
        /// Integer is too small to store in target integer type.
        NegOverflow,
        /// Value was Zero
        ///
        /// This variant will be emitted when the parsing string has a value of zero, which
        /// would be illegal for non-zero types.
        Zero,
        /// Something else.
        Other,
    }

    impl Display for ParseRownameError {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            match self {
                ParseRownameError::Empty => write!(f, "Input was empty")?,
                ParseRownameError::InvalidDigit => write!(f, "Invalid digit")?,
                ParseRownameError::PosOverflow => write!(f, "Positive overflow")?,
                ParseRownameError::NegOverflow => write!(f, "Negative overflow")?,
                ParseRownameError::Zero => write!(f, "Zero")?,
                ParseRownameError::Other => write!(f, "Other")?,
            }
            Ok(())
        }
    }

    impl Error for ParseRownameError {}

    /// Parse a row number to a row index.
    #[allow(clippy::explicit_auto_deref)]
    pub(crate) fn try_u32_from_rowname(i: KSpan<'_>) -> Result<u32, ParseRownameError> {
        match u32::from_str(i) {
            Ok(v) if v > 0 => Ok(v - 1),
            Ok(_v) => Err(ParseRownameError::Zero),
            Err(e) => Err(match e.kind() {
                IntErrorKind::Empty => ParseRownameError::Empty,
                IntErrorKind::InvalidDigit => ParseRownameError::InvalidDigit,
                IntErrorKind::PosOverflow => ParseRownameError::PosOverflow,
                IntErrorKind::NegOverflow => ParseRownameError::NegOverflow,
                IntErrorKind::Zero => ParseRownameError::Zero,
                _ => ParseRownameError::Other,
            }),
        }
    }

    /// Error for try_u32_from_colname.
    #[allow(variant_size_differences)]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) enum ParseColnameError {
        /// Invalid column character.
        InvalidChar,
        /// Invalid column name.
        InvalidColname,
    }

    impl Display for ParseColnameError {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            match self {
                ParseColnameError::InvalidChar => {
                    write!(f, "Invalid char")?;
                }
                ParseColnameError::InvalidColname => {
                    write!(f, "Invalid colname")?;
                }
            }
            Ok(())
        }
    }

    impl Error for ParseColnameError {}

    /// Parse a col label to a column index.
    pub(crate) fn try_u32_from_colname(i: KSpan<'_>) -> Result<u32, ParseColnameError> {
        let mut col = 0u32;

        for c in i.chars() {
            if !c.is_ascii_uppercase() {
                return Err(ParseColnameError::InvalidChar);
            }

            let mut v = c as u32 - b'A' as u32;
            if v == 25 {
                v = 0;
                col = (col + 1) * 26;
            } else {
                v += 1;
                col *= 26;
            }
            col += v;
        }

        if col == 0 {
            Err(ParseColnameError::InvalidColname)
        } else {
            Ok(col - 1)
        }
    }
}

#[allow(clippy::module_inception)]
mod parser {
    use crate::refs::parser::CRCode::*;
    use crate::refs::parser::tokens::{
        col, dollar_nom, dot, hashtag, row, single_quoted_string, unquoted_sheet_name,
    };
    use crate::refs::parser::{KSpan, KTokenizerError, KTokenizerResult, conv};
    use nom::Parser;
    use nom::combinator::opt;
    use nom::sequence::terminated;

    pub(crate) fn parse_iri(input: KSpan<'_>) -> KTokenizerResult<'_, Option<String>> {
        let parsed = terminated(single_quoted_string, hashtag).parse(input);

        let (rest, iri) = match parsed {
            Ok((rest, iri)) => (rest, Some(iri)),
            Err(nom::Err::Error(e)) if e.code == CRSingleQuoteStart => (input, None),
            Err(nom::Err::Error(e)) if e.code == CRHash => (input, None),
            Err(e) => return Err(e),
        };

        Ok((rest, iri))
    }
    /// Sheet name
    pub(crate) fn parse_sheet_name(input: KSpan<'_>) -> KTokenizerResult<'_, Option<String>> {
        (
            opt(dollar_nom),
            opt(single_quoted_string.or(unquoted_sheet_name)),
            dot,
        )
            .map(|(_, sheet_name, _)| sheet_name)
            .parse(input)
    }

    pub(crate) fn parse_row(input: KSpan<'_>) -> KTokenizerResult<'_, (bool, u32)> {
        let (rest, (abs, value)) = row(input)?;
        let row = conv::try_u32_from_rowname(value)
            .map_err(|_| nom::Err::Error(KTokenizerError::new(CRRowInteger, value)))?;
        Ok((rest, (conv::try_bool_from_abs_flag(abs), row)))
    }

    pub(crate) fn parse_col(input: KSpan<'_>) -> KTokenizerResult<'_, (bool, u32)> {
        let (rest, (abs, value)) = col(input)?;
        let col = conv::try_u32_from_colname(value)
            .map_err(|_| nom::Err::Error(KTokenizerError::new(CRColInteger, value)))?;
        Ok((rest, (conv::try_bool_from_abs_flag(abs), col)))
    }
}

mod tokens {
    use crate::refs::parser::CRCode::*;
    use crate::refs::parser::conv::unquote_single;
    use crate::refs::parser::{KSpan, KTokenizerResult, with_code};
    use nom::Parser;
    use nom::branch::alt;
    use nom::bytes::complete::{tag, take_while1};
    use nom::character::complete::{alpha1, char as nchar, digit1};
    use nom::combinator::{opt, recognize};
    use nom::multi::{count, many0};

    const SINGLE_QUOTE: char = '\'';

    /// SingleQuoted ::= "'" ([^'] | "''")+ "'"
    /// Parse a quoted string. A double quote within is an escaped quote.
    /// Returns the string within the outer quotes. The double quotes are not
    /// reduced.
    pub(crate) fn single_quoted_string(input: KSpan<'_>) -> KTokenizerResult<'_, String> {
        recognize((
            with_code(CRSingleQuoteStart, recognize(nchar(SINGLE_QUOTE))),
            with_code(
                CRString,
                recognize(many0(alt((
                    take_while1(|v| v != SINGLE_QUOTE),
                    recognize(count(nchar(SINGLE_QUOTE), 2)),
                )))),
            ),
            with_code(CRSingleQuoteEnd, recognize(nchar(SINGLE_QUOTE))),
        ))
        .map(unquote_single)
        .parse(input)
    }

    /// Hashtag
    pub(crate) fn hashtag(input: KSpan<'_>) -> KTokenizerResult<'_, KSpan<'_>> {
        with_code(CRHash, tag("#")).parse(input)
    }

    const T: bool = true;
    const F: bool = false;

    const SHEET_NAME: [bool; 128] = [
        F, F, F, F, F, F, F, F, F, F, F, F, F, F, F, F, //
        F, F, F, F, F, F, F, F, F, F, F, F, F, F, F, F, //
        F, F, F, F, F, F, F, F, F, F, F, F, F, F, F, F, //  !"#$%&'()*+,-./
        T, T, T, T, T, T, T, T, T, T, F, F, F, F, F, F, // 0123456789:;<=>?
        F, T, T, T, T, T, T, T, T, T, T, T, T, T, T, T, // @ABCDEFGHIJKLMNO
        T, T, T, T, T, T, T, T, T, T, T, F, F, F, F, T, // PQRSTUVWXYZ[\]^_
        F, T, T, T, T, T, T, T, T, T, T, T, T, T, T, T, // `abcdefghijklmno
        T, T, T, T, T, T, T, T, T, T, T, F, F, F, F, F, // pqrstuvwxyz{|}~
    ];

    // SheetName ::= QuotedSheetName | '$'? [^\]\. #$']+
    // QuotedSheetName ::= '$'? SingleQuoted
    pub(crate) fn unquoted_sheet_name(i: KSpan<'_>) -> KTokenizerResult<'_, String> {
        with_code(
            CRUnquotedName,
            take_while1(|v| {
                if (v as i32) < 128 {
                    SHEET_NAME[v as usize]
                } else {
                    true
                }
            }),
        )
        .map(|v: KSpan<'_>| v.to_string())
        .parse(i)
    }

    /// Parse dollar
    pub(crate) fn dollar_nom(input: KSpan<'_>) -> KTokenizerResult<'_, KSpan<'_>> {
        with_code(CRDollar, tag("$")).parse(input)
    }

    /// Parse dot
    pub(crate) fn dot(input: KSpan<'_>) -> KTokenizerResult<'_, KSpan<'_>> {
        with_code(CRDot, tag(".")).parse(input)
    }

    /// Parse colon
    pub(crate) fn colon(input: KSpan<'_>) -> KTokenizerResult<'_, KSpan<'_>> {
        with_code(CRColon, tag(":")).parse(input)
    }

    // Column ::= '$'? [A-Z]+
    /// Column label
    pub(crate) fn col(i: KSpan<'_>) -> KTokenizerResult<'_, (Option<KSpan<'_>>, KSpan<'_>)> {
        (
            opt(dollar_nom), //
            with_code(CRCol, alpha1),
        )
            .parse(i)
    }

    // Row ::= '$'? [1-9] [0-9]*
    /// Row label
    pub(crate) fn row(i: KSpan<'_>) -> KTokenizerResult<'_, (Option<KSpan<'_>>, KSpan<'_>)> {
        (
            opt(dollar_nom), //
            with_code(CRRow, digit1),
        )
            .parse(i)
    }
}

#[cfg(test)]
mod tests {
    use crate::refs::parser::CRCode::*;
    use crate::refs::parser::tokens::{col, row};
    use crate::refs::parser::{parse_cell_range, parse_cell_ref, parse_col_range, parse_row_range};
    use crate::{CellRange, CellRef, ColRange, RowRange};

    #[test]
    pub(crate) fn test_col() {
        assert!(matches!(col(""), Err(nom::Err::Error(error)) if error.code == CRCol));
        assert!(col("$A").is_ok());
        assert!(matches!(col("$"), Err(nom::Err::Error(error)) if error.code == CRCol));
        assert!(col("A").is_ok());
        assert_eq!(col("$A ").unwrap().0, " ");
    }

    #[test]
    pub(crate) fn test_row() {
        assert!(matches!(row(""), Err(nom::Err::Error(error)) if error.code == CRRow));
        assert!(row("$1").is_ok());
        assert!(matches!(row("$"), Err(nom::Err::Error(error)) if error.code == CRRow));
        assert!(row("1").is_ok());
        assert_eq!(row("$1 ").unwrap().0, " ");
    }

    #[test]
    pub(crate) fn test_cellref() {
        fn iri(result: &CellRef, test: &str) -> bool {
            match result.iri() {
                Some(iri) => iri == test,
                None => false,
            }
        }
        fn table(result: &CellRef, test: &str) -> bool {
            match result.table() {
                Some(table) => table == test,
                None => false,
            }
        }
        fn row_col(result: &CellRef, test: &(u32, u32)) -> bool {
            (result.row(), result.col()) == *test
        }
        fn absolute(result: &CellRef, test: &(bool, bool)) -> bool {
            (result.row_abs(), result.col_abs()) == *test
        }

        assert!(parse_cell_ref("").is_err());
        {
            let (_, value) = parse_cell_ref("'iri'#.A1").unwrap();
            assert!(iri(&value, "iri"));
        };
        {
            let (_, value) = parse_cell_ref("'iri'#.A1").unwrap();
            assert!(iri(&value, "iri"));
        };
        {
            let (_, value) = parse_cell_ref("'sheet'.A1").unwrap();
            assert!(table(&value, "sheet"));
        };
        {
            let (_, value) = parse_cell_ref(".A1").unwrap();
            assert!(row_col(&value, &(0, 0)));
            assert!(absolute(&value, &(false, false)));
        };
        assert!(matches!(parse_cell_ref(".A"), Err(nom::Err::Error(error)) if error.code == CRRow));
        assert!(matches!(parse_cell_ref(".1"), Err(nom::Err::Error(error)) if error.code == CRCol));
        assert!(matches!(parse_cell_ref("A1"), Err(nom::Err::Error(error)) if error.code == CRDot));
        {
            let (_, value) = parse_cell_ref(".$A$1").unwrap();
            assert!(row_col(&value, &(0, 0)));
            assert!(absolute(&value, &(true, true)));
        };
        assert!(
            matches!(parse_cell_ref(".$A $1"), Err(nom::Err::Error(error)) if error.code == CRRow)
        );
        assert!(
            matches!(parse_cell_ref(".$ A$1"), Err(nom::Err::Error(error)) if error.code == CRCol)
        );
        assert!(
            matches!(parse_cell_ref(".$A$ 1"), Err(nom::Err::Error(error)) if error.code == CRRow)
        );
        assert!(
            matches!(parse_cell_ref(".$A$$1"), Err(nom::Err::Error(error)) if error.code == CRRow)
        );
        assert!(
            matches!(parse_cell_ref(".$$A$$1"), Err(nom::Err::Error(error)) if error.code == CRCol)
        );
        {
            let (_, value) = parse_cell_ref("'iri'#$'sheet'.$A$1").unwrap();
            assert!(iri(&value, "iri"));
            assert!(table(&value, "sheet"));
        };
    }

    #[test]
    pub(crate) fn test_cellrange() {
        fn iri(result: &CellRange, test: &str) -> bool {
            match result.iri() {
                Some(iri) => iri == test,
                None => false,
            }
        }
        fn table(result: &CellRange, test: &str) -> bool {
            match result.table() {
                Some(table) => table == test,
                None => false,
            }
        }
        fn to_table(result: &CellRange, test: &str) -> bool {
            match result.to_table() {
                Some(to_table) => to_table == test,
                None => false,
            }
        }
        fn row_col(result: &CellRange, test: &(u32, u32)) -> bool {
            (result.row(), result.col()) == *test
        }
        fn to_row_col(result: &CellRange, test: &(u32, u32)) -> bool {
            (result.to_row(), result.to_col()) == *test
        }
        fn absolute(result: &CellRange, test: &(bool, bool)) -> bool {
            (result.row_abs(), result.col_abs()) == *test
        }
        fn to_absolute(result: &CellRange, test: &(bool, bool)) -> bool {
            (result.to_row_abs(), result.to_col_abs()) == *test
        }

        assert!(matches!(parse_cell_range(""), Err(nom::Err::Error(error)) if error.code == CRDot));
        {
            let (_, value) = parse_cell_range("'iri'#.A1:.C3").unwrap();
            assert!(iri(&value, "iri"));
        };
        {
            let (_, value) = parse_cell_range("'sheet'.A1:.C3").unwrap();
            assert!(table(&value, "sheet"));
        };
        {
            let (_, value) = parse_cell_range(".A1:.C3").unwrap();
            assert!(row_col(&value, &(0, 0)));
            assert!(to_row_col(&value, &(2, 2)));
        };
        {
            let (_, value) = parse_cell_range(".$A$1:.$C$3").unwrap();
            assert!(row_col(&value, &(0, 0)));
            assert!(absolute(&value, &(true, true)));
            assert!(to_row_col(&value, &(2, 2)));
            assert!(to_absolute(&value, &(true, true)));
        };
        {
            let (_, value) = parse_cell_range("'fun'.$A$1:'nofun'.$C$3").unwrap();
            assert!(table(&value, "fun"));
            assert!(to_table(&value, "nofun"));
        };
        assert!(parse_cell_range(".A1:.C3").is_ok());
        assert!(
            matches!(parse_cell_range(".A1:.3"), Err(nom::Err::Error(error)) if error.code == CRCol)
        );
        assert!(
            matches!(parse_cell_range(".A1:.C"), Err(nom::Err::Error(error)) if error.code == CRRow)
        );
        assert!(
            matches!(parse_cell_range(".A:.C3"), Err(nom::Err::Error(error)) if error.code == CRRow)
        );
        assert!(
            matches!(parse_cell_range(".1:.C3"), Err(nom::Err::Error(error)) if error.code == CRCol)
        );
        assert!(
            matches!(parse_cell_range(":.C3"), Err(nom::Err::Error(error)) if error.code == CRDot)
        );
        assert!(
            matches!(parse_cell_range("A1:C3"), Err(nom::Err::Error(error)) if error.code == CRDot)
        );
        {
            let (_, value) = parse_cell_range("'external'#'fun'.$A$1:'nofun'.$C$3").unwrap();
            assert!(table(&value, "fun"));
            assert!(to_table(&value, "nofun"));
        };
    }

    #[test]
    pub(crate) fn colrange() {
        fn iri(result: &ColRange, test: &str) -> bool {
            match result.iri() {
                Some(iri) => iri == test,
                None => false,
            }
        }
        fn sheet_name(result: &ColRange, test: &str) -> bool {
            match result.table() {
                Some(table) => table == test,
                None => false,
            }
        }
        fn col_col(result: &ColRange, test: &(u32, u32)) -> bool {
            (result.col(), result.to_col()) == *test
        }

        assert!(matches!(parse_col_range(""), Err(nom::Err::Error(error)) if error.code == CRDot));
        {
            let (_, value) = parse_col_range("'iri'#.A:.C").unwrap();
            assert!(iri(&value, "iri"));
        };
        {
            let (_, value) = parse_col_range("'sheet'.A:.C").unwrap();
            assert!(sheet_name(&value, "sheet"));
        };
        {
            let (_, value) = parse_col_range(".A:.C").unwrap();
            assert!(col_col(&value, &(0, 2)));
        };
        assert!(
            matches!(parse_col_range(".1:"), Err(nom::Err::Error(error)) if error.code == CRCol)
        );
        assert!(
            matches!(parse_col_range(".A"), Err(nom::Err::Error(error)) if error.code == CRColon)
        );
        assert!(matches!(parse_col_range(":"), Err(nom::Err::Error(error)) if error.code == CRDot));
        assert!(
            matches!(parse_col_range(":.A"), Err(nom::Err::Error(error)) if error.code == CRDot)
        );
        assert!(
            matches!(parse_col_range(":A"), Err(nom::Err::Error(error)) if error.code == CRDot)
        );
        assert!(
            matches!(parse_col_range(".5:.7"), Err(nom::Err::Error(error)) if error.code == CRCol)
        );
        {
            let (_, value) = parse_col_range("'iri'#'sheet'.$A:.$C").unwrap();
            assert!(iri(&value, "iri"));
            assert!(sheet_name(&value, "sheet"));
        };
    }

    #[test]
    pub(crate) fn rowrange() {
        fn iri(result: &RowRange, test: &str) -> bool {
            match result.iri() {
                Some(iri) => iri == test,
                None => false,
            }
        }
        fn sheet_name(result: &RowRange, test: &str) -> bool {
            match result.table() {
                Some(table) => table == test,
                None => false,
            }
        }
        fn row_row(result: &RowRange, test: &(u32, u32)) -> bool {
            (result.row(), result.to_row()) == *test
        }

        assert!(matches!(parse_row_range(""), Err(nom::Err::Error(error)) if error.code == CRDot));
        {
            let (_, value) = parse_row_range("'iri'#.1:.3").unwrap();
            assert!(iri(&value, "iri"));
        };
        {
            let (_, value) = parse_row_range("'sheet'.1:.3").unwrap();
            assert!(sheet_name(&value, "sheet"));
        };
        {
            let (_, value) = parse_row_range(".1:.3").unwrap();
            assert!(row_row(&value, &(0, 2)));
        };
        assert!(
            matches!(parse_row_range(".1:"), Err(nom::Err::Error(error)) if error.code == CRDot)
        );
        assert!(
            matches!(parse_row_range(".1"), Err(nom::Err::Error(error)) if error.code == CRColon)
        );
        assert!(matches!(parse_row_range(":"), Err(nom::Err::Error(error)) if error.code == CRDot));
        assert!(
            matches!(parse_row_range(":.1"), Err(nom::Err::Error(error)) if error.code == CRDot)
        );
        assert!(
            matches!(parse_row_range(".C:.E"), Err(nom::Err::Error(error)) if error.code == CRRow)
        );
        {
            let (_, value) = parse_row_range("'iri'#'sheet'.$1:.$3").unwrap();
            assert!(iri(&value, "iri"));
            assert!(sheet_name(&value, "sheet"));
        };
    }
}
