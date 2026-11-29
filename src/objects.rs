use std::{fmt::Display, thread::sleep, time};

use arboard::Clipboard;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::util::argparser::{KeyField, LoginField};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum VaultEntry {
    #[serde(rename = "login")]
    Login(LoginDetails),
    #[serde(rename = "key")]
    Key(KeyDetails),
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoginDetails {
    pub account_name: String,
    pub user_name: String,
    pub password: String,
    pub created_at: DateTime<Utc>,
    pub password_last_changed: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KeyDetails {
    pub key_name: String,
    pub description: String,
    pub user_name: String,
    pub key_value: String,
    pub created_at: DateTime<Utc>,
    pub key_last_changed: DateTime<Utc>,
}

impl From<LoginDetails> for VaultEntry {
    fn from(value: LoginDetails) -> Self {
        VaultEntry::Login(value)
    }
}

impl From<KeyDetails> for VaultEntry {
    fn from(value: KeyDetails) -> Self {
        VaultEntry::Key(value)
    }
}

impl Display for VaultEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Login(acc) => write!(f, "{}", acc),
            Self::Key(key) => write!(f, "{}", key),
        }
    }
}

impl Display for LoginDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.account_name)
    }
}

impl Display for KeyDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.key_name)
    }
}

impl VaultEntry {
    pub fn print(&self) {
        match self {
            Self::Key(key) => key.print(),
            Self::Login(acc) => acc.print(),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Login(login) => &login.account_name,
            Self::Key(key) => &key.key_name,
        }
    }

    pub fn to_csv(&self) -> String {
        match self {
            Self::Key(api) => format!(
                "key,{},{},{},{}",
                api.key_name, api.user_name, api.description, api.key_value
            ),

            Self::Login(login) => format!(
                "login,{},{},{}",
                login.account_name, login.user_name, login.password
            ),
        }
    }
}

impl LoginDetails {
    pub fn print(&self) {
        println!("Name:          {}", self.account_name);
        println!("User:          {}", self.user_name);
        println!("Pass:          {}", self.password);
        println!(
            "Created:       {}",
            self.created_at.with_timezone(&chrono::Local)
        );
        println!(
            "Last Changed:  {}",
            self.password_last_changed.with_timezone(&chrono::Local)
        );
        println!();
    }

    pub fn print_field(&self, field: LoginField, with_prefix: bool) {
        let field_label = self.field_label(field).unwrap_or("");

        let field_value = self.field(field).unwrap_or("");

        if with_prefix {
            print!("{}:   ", field_label);
        }
        println!("{}", field_value);
    }

    fn field_label(&self, field: LoginField) -> Option<&str> {
        match field {
            LoginField::User => Some("User"),
            LoginField::Pass => Some("Pass"),
            LoginField::Name => Some("Name"),
        }
    }

    pub fn field(&self, field: LoginField) -> Option<&str> {
        match field {
            LoginField::User => Some(&self.user_name),
            LoginField::Name => Some(&self.account_name),
            LoginField::Pass => Some(&self.password),
        }
    }

    pub fn send_field_to_clipboard(&self, field: LoginField) -> anyhow::Result<()> {
        let data = self.field(field).unwrap_or("");
        let mut clipboard = Clipboard::new()?;

        clipboard.set_text(data)?;
        // to stop clipboard from being dropped early which causes an error on linux
        sleep(time::Duration::from_millis(5));
        Ok(())
    }
}

impl KeyDetails {
    pub fn print(&self) {
        println!("Name:          {}", self.key_name);
        println!("User:          {}", self.user_name);
        println!("Desc:          {}", self.description);
        println!("Key:           {}", self.key_value);
        println!(
            "Created:       {}",
            self.created_at.with_timezone(&chrono::Local)
        );
        println!(
            "Last Changed:  {}",
            self.key_last_changed.with_timezone(&chrono::Local)
        );
        println!();
    }

    fn field_label(&self, field: KeyField) -> Option<&str> {
        match field {
            KeyField::Name => Some("Name"),
            KeyField::Desc => Some("Desc"),
            KeyField::User => Some("User"),
            KeyField::Key => Some("Key"),
        }
    }

    pub fn field(&self, field: KeyField) -> Option<&str> {
        match field {
            KeyField::Name => Some(&self.key_name),
            KeyField::Desc => Some(&self.description),
            KeyField::User => Some(&self.user_name),
            KeyField::Key => Some(&self.key_value),
        }
    }

    pub fn print_field(&self, field: KeyField, with_prefix: bool) {
        let field_label = self.field_label(field).unwrap_or("");

        let field_value = self.field(field).unwrap_or("");

        if with_prefix {
            print!("{}:   ", field_label);
        }
        println!("{}", field_value);
    }

    pub fn send_field_to_clipboard(&self, field: KeyField) -> anyhow::Result<()> {
        let data = self.field(field).unwrap_or("");
        let mut clipboard = Clipboard::new()?;

        clipboard.set_text(data)?;
        // to stop clipboard from being dropped early which causes an error on linux
        sleep(time::Duration::from_millis(5));
        Ok(())
    }
}
