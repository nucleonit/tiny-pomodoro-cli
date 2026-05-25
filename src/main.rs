use actually_beep::beep_with_hz_and_millis;
use owo_colors::OwoColorize;
use std::{
    io::{self, Write},
    thread,
    time::Duration,
};

mod dev {
    pub const DEV: bool = false;
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut pomodoro: Pomodoro = if dev::DEV {
        Pomodoro::_dev()
    } else {
        Pomodoro::default()
    };
    let arg_str = match args.get(1) {
        Some(s) => s.as_str(),
        None => {
            println!(
            "For help enter {} or {}",
            "tiny-pomodoro -h".underline(),
            "tiny-pomodoro --help".underline(),
            );
            return;
        }
    };
    let dont_stop: bool = match arg_str {
        "stop" => false,
        "dstop" => true,
        "-v" | "--version" => {
            println!(
                "tiny-pomodoro (terminal) v1.0.0 
                    author: nucleon(@nucleonit) on GitHub"
            );
            return;
        }
        "-h" | "--help" => {
            println!(
                "{}{}{}{}",
                "stop           - only 4 cycles\n",
                "dstop          - program is not stop (exit: ctrl^c)\n",
                "-t / --time    - see time codes (help doc)\n",
                "-v / --version - program version and about",
            );
            return;
        }
        "-t" | "--time" => {
            println!(
                "{}{}{}{}",
                "Work       - 25 min\n",
                "Small rest -  5 min\n",
                "Big rest   - 30 min\n",
                "Cycles     - stop=4, dstop=inf",
            );
            return;
        }
        _ => {
            println!(
                "Unknown argument! For help enter {} or {}",
                "tiny-pomodoro -h".underline(),
                "tiny-pomodoro --help".underline(),
            );
            return;
        }
    };
    pomodoro.main_cycle(dont_stop);
}

struct Pomodoro {
    n_time: u64, // 1500 secs | dev  5 secs
    s_relx: u64, //  300 secs | dev  2 secs
    b_relx: u64, // 1800 secs | dev 10 secs
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            n_time: 1500,
            s_relx: 300,
            b_relx: 1800,
        }
    }
}

impl Pomodoro {
    fn main_cycle(&mut self, dont_stop: bool) {
        if !dont_stop {
            for i in 0..4 {
                match i {
                    0..=2 => {
                        self.working_cycle(false);
                    }
                    3 => {
                        self.working_cycle(true);
                    }
                    _ => {}
                }
            }
        } else {
            let mut iter_var = 0;
            loop {
                match iter_var {
                    0..=2 => {
                        self.working_cycle(false);
                        iter_var += 1;
                    }
                    3 => {
                        self.working_cycle(true);
                        iter_var = 0;
                    }
                    _ => {}
                }
            }
        }
    }
    fn working_cycle(&mut self, four: bool) {
        while self.n_time != 0 {
            thread::sleep(Duration::from_secs(1));
            self.n_time -= 1;
            print!(
                "\rWork hard! {} to rest     ",
                Self::fmt_time(self.n_time).bright_green(),
            );
            io::stdout().flush().unwrap();
        }
        beep_with_hz_and_millis(1000, 150).unwrap();
        if !four {
            Self::relaxes(self, false);
        } else {
            Self::relaxes(self, true);
        }
        Self::update_params(self, dev::DEV);
    }
    fn relaxes(&mut self, is_big: bool) {
        if !is_big {
            while self.s_relx != 0 {
                thread::sleep(Duration::from_secs(1));
                self.s_relx -= 1;
                print!(
                    "\rRest! {} to the next cycle     ",
                    Self::fmt_time(self.s_relx).bright_green(),
                );
                io::stdout().flush().unwrap();
            }
        } else {
            while self.b_relx != 0 {
                thread::sleep(Duration::from_secs(1));
                self.b_relx -= 1;
                print!(
                    "\rRest! {} to the next cycle     ",
                    Self::fmt_time(self.b_relx as u64).bright_green(),
                );
                io::stdout().flush().unwrap();
            }
        }
        beep_with_hz_and_millis(800, 150).unwrap();
        Self::update_params(self, dev::DEV);
    }
    fn update_params(&mut self, dev: bool) {
        if !dev {
            self.n_time = 1500;
            self.s_relx = 300;
            self.b_relx = 1800;
        } else {
            self.n_time = 5;
            self.s_relx = 2;
            self.b_relx = 10;
        }
    }
    fn fmt_time(time: u64) -> String {
        let min = time / 60;
        let sec = time % 60;
        format!("{}:{:02}", min, sec)
    }
    fn _dev() -> Self {
        Self {
            n_time: 5,
            s_relx: 2,
            b_relx: 10,
        }
    }
}
