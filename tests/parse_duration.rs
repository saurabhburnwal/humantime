use std::time::Duration;

use humantime::parse_duration;

#[test]
fn millisecond_full_spellings() {
    assert_eq!(
        parse_duration("1 millisecond"),
        Ok(Duration::from_millis(1))
    );
    assert_eq!(
        parse_duration("2 milliseconds"),
        Ok(Duration::from_millis(2))
    );
    assert_eq!(parse_duration("1millisecond"), Ok(Duration::from_millis(1)));
    assert_eq!(
        parse_duration("2milliseconds"),
        Ok(Duration::from_millis(2))
    );
    assert_eq!(
        parse_duration("1.5 milliseconds"),
        Ok(Duration::from_micros(1500))
    );
    assert_eq!(
        parse_duration("1s 250 milliseconds"),
        Ok(Duration::from_millis(1250))
    );
}

#[test]
fn millisecond_abbreviations_still_work() {
    assert_eq!(parse_duration("1ms"), Ok(Duration::from_millis(1)));
    assert_eq!(parse_duration("3 msec"), Ok(Duration::from_millis(3)));
    assert_eq!(parse_duration("4millis"), Ok(Duration::from_millis(4)));
}
