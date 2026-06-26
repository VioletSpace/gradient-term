use std::slice::Iter;
use self::Command::*;

use crate::{Facility, State, inp, out};

#[derive(Clone)]
pub enum Command {
    Exit,
    Flist,
    Fswitch,
    Help,
    Info,
    Ls,
}

impl Command {
    pub fn get_command(command: &str) -> Result<Command, String> {
        let clist: Vec<&Command> = Self::iterator().filter(|x| {x.help_msg(2) == command}).collect();
        if clist.len() < 1 {
            return Err(format!("Command \"{}\" not recognised.", command));
        }
        return Ok(clist[0].clone());
    }

    pub fn handle(&self, args: &[String], state: &mut State) {
        match self {
            Command::Exit => out("Exiting.\n"),
            Command::Flist => Self::flist(state),
            Command::Fswitch => Self::fswitch(args, state),
            Command::Help => Self::help(args),
            Command::Info => Self::info(args, state),
            Command::Ls => Self::ls(args, state),
        }
    }

    pub fn iterator() -> Iter<'static, Command> {
        static COMMANDS: [Command; 6] = [Exit, Flist, Fswitch, Help, Info, Ls];
        COMMANDS.iter()
    }

    fn flist(state: &mut State) {
        out("KNOWN FACILITIES\n");
        let mut sorted = state.knowns.clone();
        sorted.sort();
        for f in &sorted {
            out(&format!("    {}\n\n", f));
        }
    }

    fn fswitch(args: &[String], state: &mut State) {
        if args.len() < 1 {
            out(&crate::fmt_term_err("No [facility-id] specified, but required."));
            return;
        }

        let st = state.layout.clone();
        let fres = st.get_fac(&args[0], &state);
        let f = match fres {
            Ok(f) => f,
            Err(s) => {
                out(&crate::fmt_term_err(&s));
                return;
            },
        };

        match Self::checkauth(state, f) {
            Ok(_) => {},
            Err(s) => {
                out(&crate::fmt_term_err(&s));
                return;
            }
        }

        out(&format!("Switched to facility {}\n", f.name));
        state.fac = f.name.clone();
    }

    fn help_msg(&self, htype: i32) -> String {
        let mut hstr;
        if htype == 0 { // short summary
            match self {
                Command::Exit => "exits the terminal",
                Command::Flist => "lists all known facilities",
                Command::Fswitch => "switches to specified facility computer",
                Command::Help => "displays this message",
                Command::Info => "information about facilities",
                Command::Ls => "lists data in facility computer",
            }.to_string()
        } else if htype == 1 { // Syntax
            match self {
                Command::Exit => "    exit",
                Command::Flist => "    flist",
                Command::Fswitch => "    fswitch [facility-id]",
                Command::Help => "    help\n\n    help [cmdlet]",
                Command::Info => "    info\n\n    info [facility-id]",
                Command::Ls => "    ls\n\n    ls [path]",
            }.to_string()
        } else if htype == 2 { // cmd name
            match self {
                Command::Exit => "exit",
                Command::Flist => "flist",
                Command::Fswitch => "fswitch",
                Command::Help => "help",
                Command::Info => "info",
                Command::Ls => "ls",
            }.to_string()
        } else { // full remarks
            match self {
                Command::Exit => "    Exits the terminal.\n    This saves the user session to a file which can be used to resume the campaign at a later date.",
                Command::Flist => "    Lists all known facilities.\n    \"Known\" in this context means that a facility has been encountered through an info command.",
                Command::Fswitch => "    Switch to facility computer of facility specified.\n    This action may prompt authentification.",
                Command::Help => {
                    hstr = "    Displays help information about cmdlets, by default itself.\n".to_string()
                         + "    Available cmdlets:\n";
                    for c in Self::iterator() {
                        hstr += &format!("\n      {} - {}", c.help_msg(2), c.help_msg(0));
                    }
                    &hstr
                },
                Command::Info => "    Displays information about facilities, by default the facility this terminal is logged in to.\n    This includes descriptions as well as sensor information like occupation or radiation hazards\n    and interactable objects like doors or turrets.\n    This action may prompt authentification.",
                Command::Ls => "    Lists accessible data in facility computer.",
            }.to_string()
        }
        
    }

    fn help(args: &[String]) {
        let cmd = if args.len() < 1 {
            &Self::Help
        } else {
            let clist: Vec<&Command> = Self::iterator().filter(|x| {x.help_msg(2) == args[0]}).collect();
            if clist.len() < 1 {
                out(&crate::fmt_term_err(&format!("cmdlet \"{}\" not found", args[0])));
                return;
            }
            clist[0] 
        };
        out(&format!("\nNAME\n    {}\n\nSYNTAX\n{}\n\n\nREMARKS\n{}\n\n", cmd.help_msg(2), cmd.help_msg(1), cmd.help_msg(3)));
    }

    fn checkauth(state: &mut State, f: &Facility) -> Result<String, String> {
        if f.auth == "" {
            return Ok("Success - No auth required".to_string())
        }
        for fid in &state.auths {
            if *fid == f.name {
                return Ok("Success - Already authorised".to_string())
            }
        }
        for _ in 0..3 {
            out("Enter pwd: ");
            let pwd = &inp()[0];
            if *pwd == f.auth {
                state.auths.push(f.name.clone());
                return Ok("Success - Authorised".to_string());
            }
            out("Wrong pwd.\n");
        }

        Err("Not authorised".to_string())
    }

    /// List facility information
    fn info(args: &[String], state: &mut State) {
        let fac = if args.len() < 1 {
            &state.fac.clone()
        } else {
            &args[0]
        };

        let st = state.layout.clone();
        let fres = st.get_fac(fac, &state);
        let f = match fres {
            Ok(f) => f,
            Err(s) => {
                out(&crate::fmt_term_err(&s));
                return;
            },
        };

        match Self::checkauth(state, f) {
            Ok(_) => {},
            Err(s) => {
                out(&crate::fmt_term_err(&s));
                return;
            }
        }
        
        out(&format!(
            "INFORMATION \"{}\"\n\nDESCRIPTION\n    {}\n\n GRAVITY\n {}\n\n",
            fac,
            f.desc,
            f.grav
        ));
        out(&format!("ATMOSPHERE COMPOSITION \n"));
        for (i, names) in f.natm.iter().enumerate() {
            let val = f.patm[i];
                out(&format!("{names}:{val} \n"));
            
        };

        out(&format!("\n"));

        let doors = state.layout.get_doors(fac);
        if doors.len() > 0 {
            out("\nDOORS\n");
            for d in doors {
                let dest = if d.a == *fac {&d.b} else {&d.a};
                if !state.knowns.contains(dest) {
                    state.knowns.push(dest.clone());
                }
                let status = if d.open {"open"} else {"closed"};
                out(&format!("    {} => {} ({})\n\n", d.id, dest, status));
            }
        }
    }

    fn ls(_args: &[String], state: &State) {
        out(&format!("Listing data in {}:\n", state.fac));
    }
}