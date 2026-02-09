use std::time::Duration;

#[inline(always)]
pub fn print_time_measure(times: Vec<Duration>) {
    let mut sorted = times;
    sorted.sort();
    // 最大値
    let max = sorted.last().unwrap_or(&Duration::ZERO);
    // 中央値
    let median = if sorted.len().is_multiple_of(2) {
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
