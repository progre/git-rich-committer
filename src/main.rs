mod regex;

#[cfg(feature = "time_measure")]
use std::time::{Duration, Instant};

use std::{
    borrow::Cow,
    io::{self, BufRead, StdoutLock, Write},
};

use chrono::{NaiveDateTime, TimeDelta};

use crate::regex::{extract_author_and_committer, remove_committer, replace_committer};

const TIMESTAMP_FMT: &str = "%Y-%m-%dT%H:%M";

fn main() {
    let mut stdout_lock = io::stdout().lock();
    #[cfg(feature = "time_measure")]
    let mut times = Vec::new();
    for line in io::stdin().lock().lines() {
        #[cfg(feature = "time_measure")]
        let start = Instant::now();
        match line {
            Ok(line) => match process_line(&mut stdout_lock, &line) {
                Ok(()) => {
                    #[cfg(feature = "time_measure")]
                    times.push(start.elapsed());
                    continue;
                }
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => break,
                Err(e) => panic!("Error processing line: {}", e),
            },
            Err(e) => panic!("Error reading line: {}", e),
        }
    }
    #[cfg(feature = "time_measure")]
    {
        let mut sorted = times.clone();
        sorted.sort();
        // 最大値
        let max = sorted.last().unwrap_or(&Duration::ZERO);
        // 中央値
        let median = if sorted.len() % 2 == 0 {
            let mid = sorted.len() / 2;
            (sorted[mid - 1] + sorted[mid]) / 2
        } else {
            sorted[sorted.len() / 2]
        };
        // 平均
        let average = sorted.iter().sum::<Duration>() / sorted.len() as u32;
        println!("最大値: {:?}", max);
        println!("中央値: {:?}", median);
        println!("平均: {:?}", average);
    }
}

fn process_line(stdout: &mut StdoutLock, line: &str) -> io::Result<()> {
    let Some((author_timestamp, author_name, committer_timestamp, committer_name)) =
        extract_author_and_committer(line)
    else {
        return stdout.write_fmt(format_args!("{line}\n"));
    };
    if author_timestamp == committer_timestamp && author_name == committer_name {
        stdout.write_fmt(format_args!("{}\n", remove_committer(line)))?;
    } else {
        let line = compress_commit(
            line,
            author_timestamp,
            author_name,
            committer_timestamp,
            committer_name,
        );
        stdout.write_fmt(format_args!("{line}\n",))?;
    }
    Ok(())
}

fn compress_commit<'a>(
    line: &'a str,
    author_timestamp: &str,
    author_name: &str,
    committer_timestamp: &str,
    committer_name: &str,
) -> Cow<'a, str> {
    let author_timestamp = NaiveDateTime::parse_from_str(author_timestamp, TIMESTAMP_FMT).unwrap();
    let committer_timestamp =
        NaiveDateTime::parse_from_str(committer_timestamp, TIMESTAMP_FMT).unwrap();
    let diff_days = committer_timestamp.date() - author_timestamp.date();
    let timestamp = if diff_days < TimeDelta::days(1) {
        committer_timestamp.format("%H:%M")
    } else if diff_days < TimeDelta::days(365) {
        committer_timestamp.format("%m/%d %H:%M")
    } else {
        return Cow::Borrowed(line);
    };
    replace_committer(line, timestamp, author_name != committer_name)
}
