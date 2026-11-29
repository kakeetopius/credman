use std::{fmt::Display, time::Duration};

use inquire::*;

pub fn get_terminal_input(prompt: &str, confirm: bool, private: bool) -> anyhow::Result<String> {
    if private {
        return get_private_input(prompt, confirm);
    }
    let prompt = &format!("{}: ", prompt);

    let input = Text::new(prompt).prompt()?;
    Ok(input)
}

pub fn get_terminal_input_with_suggestions<T>(
    prompt: &str,
    suggestions: Vec<T>,
) -> anyhow::Result<T>
where
    T: Display,
{
    let prompt = &format!("{}: ", prompt);

    let option = Select::new(prompt, suggestions).prompt()?;

    Ok(option)
}

pub fn get_multiple_selections_from_terminal<T>(
    prompt: &str,
    options: Vec<T>,
) -> anyhow::Result<Vec<T>>
where
    T: Display,
{
    let prompt = &format!("{}: ", prompt);

    let options = MultiSelect::new(prompt, options).prompt()?;
    Ok(options)
}

fn get_private_input(prompt: &str, confirm: bool) -> anyhow::Result<String> {
    let prompt = &format!("{}: ", prompt);

    let mut password = Password::new(prompt);
    if !confirm {
        password = password.without_confirmation()
    }

    let input_password = password.prompt()?;
    Ok(input_password)
}

pub fn get_user_confirmation(message: &str) -> anyhow::Result<bool> {
    let prompt = &format!("{}: ", message);
    let ans = Confirm::new(prompt).prompt()?;
    Ok(ans)
}

pub fn new_spinner(msg: String) -> indicatif::ProgressBar {
    let spinner = indicatif::ProgressBar::new_spinner().with_message(msg);
    spinner.enable_steady_tick(Duration::from_millis(100));

    let template = indicatif::ProgressStyle::with_template("{spinner:.cyan.bold} {msg}")
        .unwrap_or(indicatif::ProgressStyle::default_spinner());

    spinner.set_style(template);

    spinner
}
