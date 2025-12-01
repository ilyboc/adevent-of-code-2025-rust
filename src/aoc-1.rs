use std::fs::File;
use std::io::{BufRead, BufReader};

fn part1() {
    let file = File::open("aoc-1-1.txt").expect("Cannot open in.txt");
    let reader = BufReader::new(file);

    let parsed: Vec<(i32, i32)> = reader.lines().map(|line| {
        let s = line.expect("Failed to read line");
        let (dir, num) = s.split_at(1);
        let dir_val = match dir {
            "L" => -1,
            "R" => 1,
            _ => 0,
        };
        let num_val = num.parse::<i32>().unwrap();
        (dir_val, num_val)
    }).collect();

    let mut dial = 50;
    let mut times_turned = 0;
    for (dir, num) in parsed.iter() {
        dial = (dial + dir * num + num*100) % 100;
        if dial == 0 {
            times_turned += 1;
        }
    }

    println!("Part 1: {}", times_turned);
}

fn part2() {
    let file = File::open("aoc-1-1.txt").expect("Cannot open in.txt");
    let reader = BufReader::new(file);

    let parsed: Vec<(i32, i32)> = reader.lines().map(|line| {
        let s = line.expect("Failed to read line");
        let (dir, num) = s.split_at(1);
        let dir_val = match dir {
            "L" => -1,
            "R" => 1,
            _ => 0,
        };
        let num_val = num.parse::<i32>().unwrap();
        (dir_val, num_val)
    }).collect();

    let mut dial = 50;
    let mut times_turned = 0;
    for (dir, num) in parsed.iter() {
        if (dial + dir * num) <= 0 || (dial + dir * num) >= 100 {
            times_turned += ((dial + dir * num).abs() as f32 / 100.0).floor() as i32;
            if (dial + dir * num) <= 0 && dial != 0 {
                times_turned += 1;
            }
        }
        dial = (dial + dir * num + num*100) % 100;
    }

    println!("Part 2: {}", times_turned);
}

fn main() {
    part1();
    part2();
}