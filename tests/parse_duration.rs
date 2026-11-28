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

#[test]
fn microsecond_full_spellings() {
    assert_eq!(
        parse_duration("1 microsecond"),
        Ok(Duration::from_micros(1))
    );
    assert_eq!(
        parse_duration("2 microseconds"),
        Ok(Duration::from_micros(2))
    );
    assert_eq!(parse_duration("1microsecond"), Ok(Duration::from_micros(1)));
    assert_eq!(
        parse_duration("2microseconds"),
        Ok(Duration::from_micros(2))
    );
    assert_eq!(
        parse_duration("1.5 microseconds"),
        Ok(Duration::from_nanos(1500))
    );
    assert_eq!(
        parse_duration("1ms 250 microseconds"),
        Ok(Duration::from_micros(1250))
    );
}

#[test]
fn nanosecond_full_spellings() {
    assert_eq!(parse_duration("1 nanosecond"), Ok(Duration::from_nanos(1)));
    assert_eq!(parse_duration("2 nanoseconds"), Ok(Duration::from_nanos(2)));
    assert_eq!(parse_duration("1nanosecond"), Ok(Duration::from_nanos(1)));
    assert_eq!(parse_duration("2nanoseconds"), Ok(Duration::from_nanos(2)));
    assert_eq!(
        parse_duration("1us 250 nanoseconds"),
        Ok(Duration::from_nanos(1250))
    );
}

#[test]
fn micro_and_nano_abbreviations_still_work() {
    assert_eq!(parse_duration("3usec"), Ok(Duration::from_micros(3)));
    assert_eq!(parse_duration("78 us"), Ok(Duration::from_micros(78)));
    assert_eq!(parse_duration("163\u{b5}s"), Ok(Duration::from_micros(163)));
    assert_eq!(
        parse_duration("163\u{3bc}s"),
        Ok(Duration::from_micros(163))
    );
    assert_eq!(parse_duration("17nsec"), Ok(Duration::from_nanos(17)));
    assert_eq!(parse_duration("17nanos"), Ok(Duration::from_nanos(17)));
    assert_eq!(parse_duration("33 ns"), Ok(Duration::from_nanos(33)));
}
