use crate::validation::Validation;
use chrono::Duration;
use std::fmt::{Display, Formatter};

pub(crate) fn format_duration2(v: Duration) -> impl Display {
    struct Tmp(Duration);

    impl Display for Tmp {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            if self.0 < Duration::zero() {
                f.write_str("-")?;
            }
            let duration = self.0.abs();
            write!(
                f,
                "PT{}H{}M{}.{:09}S",
                duration.num_hours(),
                duration.num_minutes() % 60,
                duration.num_seconds() % 60,
                duration.subsec_nanos()
            )
        }
    }

    Tmp(v)
}

pub(crate) fn format_validation_condition(v: &Validation) -> impl Display + '_ {
    struct Tmp<'f>(&'f Validation);

    impl<'f> Display for Tmp<'f> {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            write!(f, "of:{}", self.0.condition())
        }
    }

    Tmp(v)
}
