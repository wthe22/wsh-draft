use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Debug)]
pub struct Spec {
    pub program_name: String,
    pub short_flag_prefix: String,
    pub long_flag_prefix: String,
    pub no_flags_after_positional: bool,
    pub flags: Vec<Flag>,
    pub positionals: Vec<Pos>,
    pub remainder: Option<Pos>,   // After all positionals
    pub passthrough: Option<Pos>, // After --
    pub groups: Vec<Group>,
    pub subcommands: Vec<Subcommand>,
    pub desc: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Flag {
    pub name: String,               // key for get()
    pub kind: FlagKind,             // default: Flag
    pub short: Vec<char>,           // e.g. vec!['v']           — supports aliases
    pub long: Vec<String>,          // e.g. vec!["verbose"]     — supports aliases
    pub value_name: Option<String>, // placeholder in help, for Opt kind
    pub desc: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FlagKind {
    Flag,
    Count,
    Store,
    List,
    Number,
    Help,
    Subcommand,
}

#[derive(Debug)]
pub struct Pos {
    pub name: String,
    pub kind: PosKind,
    pub value_name: String,
    pub desc: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PosKind {
    Single,
    Subcommand,
}

#[derive(Debug, Clone)]
pub struct Group {
    pub name: String,
    pub kind: GroupKind,
    pub members: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum GroupKind {
    MutuallyExclusive,
    Subcommands,
}

#[derive(Debug)]
pub struct Subcommand {
    pub trigger_on: String,
    pub flags: Vec<Flag>,
    pub positionals: Vec<Pos>,
    pub remainder: Option<Pos>,
    pub passthrough: Option<Pos>,
    pub groups: Vec<Group>,
    pub subcommands: Vec<Subcommand>,
}

impl Default for Spec {
    fn default() -> Self {
        Self {
            program_name: String::new(), // No default
            short_flag_prefix: "-".into(),
            long_flag_prefix: "--".into(),
            no_flags_after_positional: false,
            flags: Vec::new(),
            positionals: Vec::new(),
            remainder: None,
            passthrough: None,
            groups: Vec::new(),
            subcommands: Vec::new(),
            desc: None,
        }
    }
}

impl Spec {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            program_name: name.into(),
            ..Default::default()
        }
    }

    pub fn add_flags(&mut self, flags: Vec<Flag>) -> &mut Self {
        self.flags.extend(flags);
        self
    }

    pub fn add_positionals(&mut self, positionals: Vec<Pos>) -> &mut Self {
        self.positionals.extend(positionals);
        self
    }

    pub fn to_map(&self) -> Result<SpecMap, SpecError> {
        Ok(SpecMap::from_spec(&self)?)
    }
}

impl Flag {
    pub fn new(name: &str) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::Flag,
            short: vec![],
            long: vec![],
            value_name: None,
            desc: None,
        }
    }

    pub fn flag(name: &str, short: &[char], long: &[&str]) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::Flag,
            short: short.into(),
            long: long.iter().map(|s| s.to_string()).collect(),
            value_name: None,
            desc: None,
        }
    }

    pub fn count(name: &str, short: &[char], long: &[&str]) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::Count,
            short: short.into(),
            long: long.iter().map(|s| s.to_string()).collect(),
            value_name: None,
            desc: None,
        }
    }

    pub fn help(name: &str, short: &[char], long: &[&str]) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::Help,
            short: short.into(),
            long: long.iter().map(|s| s.to_string()).collect(),
            value_name: None,
            desc: None,
        }
    }

    pub fn store(name: &str, short: &[char], long: &[&str], value_name: impl Into<String>) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::Store,
            short: short.into(),
            long: long.iter().map(|s| s.to_string()).collect(),
            value_name: Some(value_name.into()),
            desc: None,
        }
    }

    pub fn list(name: &str, short: &[char], long: &[&str], value_name: impl Into<String>) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::List,
            short: short.into(),
            long: long.iter().map(|s| s.to_string()).collect(),
            value_name: Some(value_name.into()),
            desc: None,
        }
    }

    pub fn number(name: &str, value_name: impl Into<String>) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::Number,
            short: vec![],
            long: vec![],
            value_name: Some(value_name.into()),
            desc: None,
        }
    }

    pub fn subcommand(name: &str, short: &[char], long: &[&str]) -> Self {
        Flag {
            name: name.into(),
            kind: FlagKind::Subcommand,
            short: short.into(),
            long: long.iter().map(|s| s.to_string()).collect(),
            value_name: None,
            desc: None,
        }
    }

    pub fn desc(mut self, help: impl Into<String>) -> Self {
        self.desc = Some(help.into());
        self
    }

    pub fn is_empty(&self) -> bool {
        self.short.is_empty() && self.long.is_empty()
    }
}

impl Pos {
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Pos {
            name: name.clone(),
            kind: PosKind::Single,
            value_name: name.clone(),
            desc: None,
        }
    }

    pub fn subcommand(name: impl Into<String>) -> Self {
        let name = name.into();
        Pos {
            name: name.clone(),
            kind: PosKind::Subcommand,
            value_name: name.clone(),
            desc: None,
        }
    }

    pub fn value_name(mut self, value_name: impl Into<String>) -> Self {
        self.value_name = value_name.into();
        self
    }

    pub fn desc(mut self, help: impl Into<String>) -> Self {
        self.desc = Some(help.into());
        self
    }
}

impl Group {
    pub fn subcommands(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind: GroupKind::Subcommands,
            members: vec![], // Inferred from flags / positionals
        }
    }

    pub fn mutually_exclusive(name: impl Into<String>, members: &[&str]) -> Self {
        Self {
            name: name.into(),
            kind: GroupKind::MutuallyExclusive,
            members: members.iter().map(|&s| s.to_string()).collect(),
        }
    }
}

impl Default for Subcommand {
    fn default() -> Self {
        Self {
            trigger_on: String::new(), // No default
            flags: Vec::new(),
            positionals: Vec::new(),
            remainder: None,
            passthrough: None,
            groups: Vec::new(),
            subcommands: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct SpecMap {
    program_name: String,
    short_flag_prefix: String,
    long_flag_prefix: String,
    no_flags_after_positional: bool,

    name_id: HashMap<String, usize>,
    id_name: HashMap<usize, String>,

    short_flags: HashMap<char, usize>,
    long_flags: HashMap<String, usize>,
    number_flag: Option<usize>,
    help_flag: Option<usize>,

    positionals: Vec<usize>,
    remainder: Option<usize>,
    passthrough: Option<usize>,

    group_members: HashMap<usize, Vec<usize>>,
    name_group: HashMap<usize, usize>,

    sub_trigger_kind: SubTriggerKind,
    subcommands: HashMap<String, SpecMap>,

    action: HashMap<usize, Action>,

    desc: Option<String>,
}

impl SpecMap {
    fn register_name(&mut self, name: &String) -> Result<usize, SpecError> {
        if self.name_id.contains_key(name.as_str()) {
            return Err(SpecError::DuplicateName(name.to_string()));
        }
        let id = self.id_name.len();
        self.id_name.insert(id, name.clone());
        self.name_id.insert(name.clone(), id);
        Ok(id)
    }

    fn get_name(&self, id: usize) -> String {
        self.id_name.get(&id).cloned().unwrap()
    }

    fn register_flags(&mut self, flags: &Vec<Flag>) -> Result<(), SpecError> {
        for flag in flags {
            let name = flag.name.clone();
            let id = self.register_name(&name)?;

            match flag.kind {
                FlagKind::Number => {
                    if let Some(first) = self.number_flag {
                        return Err(SpecError::OnlyOneNumberFlagAllowed {
                            first: self.get_name(first),
                            second: name,
                        });
                    }
                    self.number_flag = Some(id);
                }
                FlagKind::Help => {
                    if let Some(first) = self.help_flag {
                        return Err(SpecError::HelpAlreadySet {
                            first: self.get_name(first),
                            second: name,
                        });
                    }
                    self.help_flag = Some(id);
                }
                FlagKind::Subcommand => match &mut self.sub_trigger_kind {
                    SubTriggerKind::None => {
                        self.sub_trigger_kind = SubTriggerKind::Flags(HashSet::new());
                    }
                    SubTriggerKind::Flags(flags) => {
                        flags.insert(name.clone());
                    }
                    SubTriggerKind::Positional(pos) => {
                        return Err(SpecError::IncompatibleSubcommandTriggers {
                            pos: pos.clone(),
                            flags: vec![name],
                        });
                    }
                },
                _ => (),
            }

            if flag.kind == FlagKind::Number {
                if !flag.is_empty() {
                    return Err(SpecError::NumberFlagShouldNotHaveFlags(name));
                }
            } else {
                if flag.is_empty() {
                    return Err(SpecError::EmptyFlag(name));
                }
            }

            for short in flag.short.iter() {
                if let Some(&existing) = self.short_flags.get(short) {
                    return Err(SpecError::DuplicateShortFlag {
                        flag: *short,
                        first: self.get_name(existing),
                        second: name,
                    });
                }
                self.short_flags.insert(*short, id);
            }
            for long in flag.long.iter() {
                if let Some(&existing) = self.long_flags.get(long) {
                    return Err(SpecError::DuplicateLongFlag {
                        flag: long.clone(),
                        first: self.get_name(existing),
                        second: name,
                    });
                }
                self.long_flags.insert(long.clone(), id);
            }
        }
        Ok(())
    }

    fn register_positionals(&mut self, positionals: &Vec<Pos>) -> Result<(), SpecError> {
        for pos in positionals {
            let name = pos.name.clone();
            let id = self.register_name(&name)?;

            if pos.kind == PosKind::Subcommand {
                match &self.sub_trigger_kind {
                    SubTriggerKind::None => {
                        self.sub_trigger_kind = SubTriggerKind::Positional(pos.name.clone());
                    }
                    SubTriggerKind::Positional(pos) => {
                        return Err(SpecError::SubcommandPositionalAlreadySet {
                            first: pos.clone(),
                            second: name,
                        });
                    }
                    SubTriggerKind::Flags(flags) => {
                        return Err(SpecError::IncompatibleSubcommandTriggers {
                            pos: name,
                            flags: flags.iter().cloned().collect(),
                        });
                    }
                }
            }
            self.positionals.push(id);
        }
        Ok(())
    }

    fn register_remainder(&mut self, remainder: &Option<Pos>) -> Result<(), SpecError> {
        if let Some(pos) = &remainder {
            let name = pos.name.clone();
            let id = self.register_name(&name)?;
            self.remainder = Some(id);
        }
        Ok(())
    }

    fn register_passthrough(&mut self, passthrough: &Option<Pos>) -> Result<(), SpecError> {
        if let Some(pos) = &passthrough {
            let name = pos.name.clone();
            let id = self.register_name(&name)?;
            self.passthrough = Some(id);
        }
        Ok(())
    }

    fn register_subcommands(&mut self, subcommands: &Vec<Subcommand>) -> Result<(), SpecError> {
        if self.sub_trigger_kind == SubTriggerKind::None {
            if subcommands.is_empty() {
                return Ok(());
            } else {
                return Err(SpecError::SubcommandArgNotSet);
            }
        }
        for sub in subcommands {
            let trigger = sub.trigger_on.clone();
            if let SubTriggerKind::Flags(flags) = &self.sub_trigger_kind {
                if !flags.contains(&trigger) {
                    return Err(SpecError::SubcommandTriggerFlagNotFound(trigger));
                }
            }
            self.subcommands
                .insert(trigger, Self::from_subcommand(self, sub)?);
        }
        Ok(())
    }

    fn from_subcommand(parent: &Self, subcommand: &Subcommand) -> Result<Self, SpecError> {
        let mut map = Self {
            program_name: subcommand.trigger_on.clone(),
            short_flag_prefix: parent.short_flag_prefix.clone(),
            long_flag_prefix: parent.long_flag_prefix.clone(),
            no_flags_after_positional: parent.no_flags_after_positional,

            ..Default::default()
        };
        map.register_flags(&subcommand.flags);
        map.register_positionals(&subcommand.positionals);
        map.register_remainder(&subcommand.remainder);
        map.register_passthrough(&subcommand.passthrough);
        map.register_subcommands(&subcommand.subcommands);
        Ok(map)
    }

    pub fn from_spec(spec: &Spec) -> Result<Self, SpecError> {
        let mut map = Self {
            program_name: spec.program_name.clone(),
            short_flag_prefix: spec.short_flag_prefix.clone(),
            long_flag_prefix: spec.long_flag_prefix.clone(),
            no_flags_after_positional: spec.no_flags_after_positional,

            ..Default::default()
        };
        map.register_flags(&spec.flags);
        map.register_positionals(&spec.positionals);
        map.register_remainder(&spec.remainder);
        map.register_passthrough(&spec.passthrough);
        map.register_subcommands(&spec.subcommands);
        Ok(map)
    }
}

impl Default for SpecMap {
    fn default() -> Self {
        Self {
            program_name: String::new(),
            short_flag_prefix: String::new(),
            long_flag_prefix: String::new(),
            no_flags_after_positional: false,

            name_id: HashMap::new(),
            id_name: HashMap::new(),

            short_flags: HashMap::new(),
            long_flags: HashMap::new(),
            number_flag: None,
            help_flag: None,

            positionals: Vec::new(),
            remainder: None,
            passthrough: None,

            group_members: HashMap::new(),
            name_group: HashMap::new(),

            sub_trigger_kind: SubTriggerKind::None,
            subcommands: HashMap::new(),

            action: HashMap::new(),

            desc: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SubTriggerKind {
    Flags(HashSet<String>),
    Positional(String),
    None,
}

impl SubTriggerKind {
    pub fn contains(&self, arg: impl AsRef<str>) -> bool {
        let arg = arg.as_ref();
        match self {
            SubTriggerKind::Flags(flags) => flags.contains(arg),
            SubTriggerKind::Positional(pos) => arg == pos,
            SubTriggerKind::None => false,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Action {
    StoreTrue,
    Count,
    StoreValue,
    ListValue,
    CaptureNumber,
    Help,
    ActivateSubcommand,
}

#[derive(Debug)]
pub enum SpecError {
    DuplicateName(String),
    DuplicateShortFlag {
        flag: char,
        first: String,
        second: String,
    },
    DuplicateLongFlag {
        flag: String,
        first: String,
        second: String,
    },
    HelpAlreadySet {
        first: String,
        second: String,
    },
    OnlyOneNumberFlagAllowed {
        first: String,
        second: String,
    },
    NumberFlagShouldNotHaveFlags(String),
    EmptyFlag(String),
    SubcommandPositionalAlreadySet {
        first: String,
        second: String,
    },
    DuplicateSubcommandTrigger(String),
    SubcommandArgNotSet,
    IncompatibleSubcommandTriggers {
        pos: String,
        flags: Vec<String>,
    },
    SubcommandTriggerFlagNotFound(String),
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SpecError::DuplicateName(name) => write!(f, "duplicate name: {}", name),
            SpecError::DuplicateShortFlag {
                flag,
                first,
                second,
            } => {
                write!(f, "duplicate short flag '{flag}' ({first} vs {second})",)
            }
            SpecError::DuplicateLongFlag {
                flag,
                first,
                second,
            } => {
                write!(
                    f,
                    "duplicate long flag: {flag} (at '{first}' and '{second}')"
                )
            }
            SpecError::HelpAlreadySet { first, second } => {
                write!(f, "help already set (at '{first}' and '{second}')")
            }
            SpecError::OnlyOneNumberFlagAllowed { first, second } => {
                write!(
                    f,
                    "only one number flag allowed (at '{first}' and '{second}')"
                )
            }
            SpecError::NumberFlagShouldNotHaveFlags(name) => {
                write!(f, "number flag should not have flags (at '{}')", name)
            }
            SpecError::EmptyFlag(name) => {
                write!(f, "empty flag (at '{}')", name)
            }
            SpecError::SubcommandPositionalAlreadySet { first, second } => {
                write!(
                    f,
                    "subcommand positional already set (at '{first}' and '{second}')"
                )
            }
            SpecError::DuplicateSubcommandTrigger(name) => {
                write!(f, "duplicate subcommand trigger: {}", name)
            }
            SpecError::SubcommandArgNotSet => {
                write!(
                    f,
                    "subcommands spec defined but subcommand flags/positional not set"
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::argparse::spec::Group;

    fn get_reddit_spec() -> Spec {
        Spec {
            program_name: "reddit".into(),
            flags: vec![
                Flag::help("help", &['h'], &["help"]).desc("Display this help message"),
                Flag::flag("version", &[], &["version"]).desc("Display the version"),
                Flag::count("verbose", &['v'], &["verbose"]).desc("Enable verbose mode"),
                Flag::flag("male", &['m', 'M'], &["male"]).desc("Specify male gender"),
                Flag::flag("female", &['f', 'F'], &["female"]).desc("Specify female gender"),
                Flag::store("age", &['a'], &["age"], "N").desc("Specify age"),
            ],
            groups: vec![Group::mutually_exclusive("gender", &["male", "female"])],
            positionals: vec![
                Pos::new("title").desc("Title of the post"),
                Pos::new("username").desc("Author"),
            ],
            remainder: Some(Pos::new("text").desc("Text of the post")),
            ..Default::default()
        }
    }

    #[test]
    fn spec_to_arg_map() {
        let spec = get_reddit_spec();
        let spec_map = SpecMap::from_spec(&spec);
        println!("{:#?}", spec_map);
    }
}
