use std::{env, fs, io::{self, Write}};

use colored::Colorize;
use serde::{Serialize, Deserialize};

mod commands;
use commands::Command;


#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct GCS {
    name: String
}


#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Layout {
    facilities: Vec<Facility>,
    doors: Vec<Door>
}

impl Layout {
    /// Get a facility from name
    pub fn get_fac(&self, fac: &str, state: &State) -> Result<&Facility, String> {
        for f in &self.facilities {
            if f.name == fac && state.knowns.contains(&f.name) {
                return Ok(f);
            }
        }
        return Err(fac.to_string() + " not found");
    }

    /// Get doors connected to a facility
    pub fn get_doors(&self, fac: &str) -> Vec<&Door> {
        let mut doors = vec![];
        for d in &self.doors {
            if d.a == fac || d.b == fac {
                doors.push(d);
            }
        }
        return doors;
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Door {
    a: String,
    b: String,
    id: String,
    open: bool
}


#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Facility {
    name: String,
    size: String,
    desc: String,
    auth: String,
    grav: f64,
    natm: Vec<String>,
    patm: Vec<f64>
}


#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Campaign {
    general: GCS,
    layout: Layout
}

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct State {
    fac: String,
    auths: Vec<String>,
    knowns: Vec<String>,
    layout: Layout
}

fn out(out: &str) {
     print!("{out}");
     io::stdout().flush().unwrap();
}

fn inp() -> Vec<String> {
    io::stdout().flush().unwrap();
    let mut input_buffer = String::new();
    let stdin = io::stdin(); 
    stdin.read_line(&mut input_buffer).unwrap();
    let command = input_buffer.trim().to_string();
    if command == "" {
        return vec![String::new()];
    }
    let res: Vec<String> = command.split_ascii_whitespace().map(str::to_string).collect();
    return res;
}

fn fmt_term_err(msg: &str) -> String {
    format!("{}{} {}\n",
        "error".red().bold(),
        ":".bold(),
        msg
    )
}


fn terminal(_camp: &Campaign, state: &mut State, usr: &str) {
    let mut command = vec![String::new()];

    while command[0] != "exit" {
        out(&format!(
                "{}@{}> ",
                usr.blue().bold(),
                (state.fac.to_ascii_lowercase()+"-term").green().bold()
            ));
        
        command = inp();
        match Command::get_command(&command[0]) {
            Ok(cmd) => cmd.handle(&command[1..], state),
            Err(msg) => out(&fmt_term_err(&msg)),
        }
    }
}

fn main() {
    print!("{esc}[2J{esc}[1;1H", esc = 27 as char);
    let args: Vec<String> = env::args().collect();
    let campaign_path = args[1].clone() + "/campaign.yaml";
    out(&format!("Opening campaign {}\n", campaign_path));
    let campaign_str = fs::read_to_string(&campaign_path)
        .expect("Should have been able to read the file");

    let camp: Campaign = yaml_serde::from_str(&campaign_str).expect("Campaign should be valid.");
    let mut state: State;

    let mut input_buffer = String::new();
    let stdin = io::stdin(); 
    out(&format!("Login to Terminal at {}:\nusr: ", &camp.general.name));
    stdin.read_line(&mut input_buffer).unwrap();
    let usr_path = args[1].clone()+"/"+&input_buffer.trim()+".yaml";
    if std::path::Path::new(&usr_path).exists() {
        out(&("Loading user ".to_string() + &input_buffer));
        let state_str = fs::read_to_string(&usr_path)
            .expect("Should have been able to read the file");
        state = yaml_serde::from_str(&state_str).expect("State should be valid")
    } else {
        out(&("Creating user ".to_string() + &input_buffer));
        state = State {
            fac: camp.layout.facilities[0].name.clone(),
            auths: vec![],
            knowns: vec![camp.layout.facilities[0].name.clone()],
            layout: camp.layout.clone() }
    }

    terminal(&camp, &mut state, &input_buffer.trim());


    let state_str = yaml_serde::to_string(&state).expect("Yaml Ser");
    fs::write(&usr_path, &state_str).unwrap();
}
