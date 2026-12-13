// 4 Colours sample: Rust
// Comments should be grey.

//! Inner doc comment.

use std::collections::HashMap;
use std::fmt;

/// Doc comment on a constant.
const MAX_POINTS: usize = 42; // numbers: orange
static GREETING: &str = "Hello, world!\n"; // strings: magenta, escapes: pink-red

/// Structs, enums and traits: blue (types).
#[derive(Debug, Clone, PartialEq)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle(f64, f64),
    Empty,
}

trait Area {
    fn area(&self) -> f64;
}

// impl blocks; `self` should be red, parameters soft yellow where declared.
impl Area for Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle(w, h) => w * h,
            Shape::Empty => 0.0,
        }
    }
}

impl<T: fmt::Display> fmt::Display for Point<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// Generics, lifetimes and where clauses.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn total_area<S>(shapes: &[S]) -> f64
where
    S: Area,
{
    shapes.iter().map(|s| s.area()).sum()
}

// Result, Option and the ? operator.
fn parse_count(input: &str) -> Result<u32, std::num::ParseIntError> {
    let n = input.trim().parse::<u32>()?;
    Ok(n * 2)
}

// Macros: println!, vec!, format!
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn main() {
    // Keywords (let, mut, if, match, for, loop, return): bold red.
    let mut counts: HashMap<String, usize> = HashMap::new();
    let words = vec!["red", "green", "blue", "orange", "red"];

    for word in &words {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }

    let enabled = true; // true / false: orange
    let maybe: Option<i32> = None;
    let point = Point { x: 1.5, y: -2.0 };
    let shapes = [Shape::Circle { radius: 1.0 }, Shape::Rectangle(2.0, 3.0), Shape::Empty];

    if let Some(value) = maybe {
        println!("value = {value}");
    } else if enabled && point.x > 0.0 {
        println!("{point} has area total {:.2}", total_area(&shapes));
    }

    let mut i = 0;
    let found = loop {
        i += 1;
        if i == 3 {
            break i * 10;
        }
    };

    // Raw strings, byte strings and chars.
    let raw = r#"raw "string" \n"#;
    let bytes = b"bytes";
    let letter = 'c';

    match parse_count("21") {
        Ok(n) if n > MAX_POINTS as u32 => println!("big: {n}"),
        Ok(n) => println!("{} {} {:?} {} {}", n, square!(found), bytes, raw, letter),
        Err(e) => eprintln!("error: {e}"),
    }

    println!("{} {:?} {}", GREETING.trim(), counts, longest("four", "colours"));

    // Bracket pairs: yellow, magenta, blue, green, orange, cyan.
    let _nested = vec![(1, [2, (3 + (4 * 5))])];
}
