// enums_advanced.rs
// Advanced enums: Option/Result patterns, state machines.

#[derive(Debug)]
enum State {
    Idle,
    Running { progress: u8 },
    Done(String),
    Failed { code: i32, msg: String },
}

impl State {
    fn is_terminal(&self) -> bool {
        matches!(self, State::Done(_) | State::Failed { .. })
    }
}

// State machine transition.
fn advance(s: State) -> State {
    match s {
        State::Idle => State::Running { progress: 0 },
        State::Running { progress } if progress < 100 => {
            State::Running { progress: progress + 25 }
        }
        State::Running { .. } => State::Done("finished".into()),
        other => other,
    }
}

fn main() {
    let mut s = State::Idle;
    while !s.is_terminal() {
        println!("{:?}", s);
        s = advance(s);
    }
    println!("{:?}", s);

    // Option combinators.
    let x: Option<i32> = Some(5);
    println!("{:?}", x.map(|v| v * 2));
    println!("{:?}", x.and_then(|v| if v > 3 { Some(v) } else { None }));
    println!("{}", x.unwrap_or(0));

    // Result combinators.
    let r: Result<i32, &str> = Ok(10);
    println!("{:?}", r.map(|v| v + 1));
}
