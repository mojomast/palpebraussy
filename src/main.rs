use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use palpebra::{classify_episode, parse_episode_json, render_report, EyelidEpisode, Scenario};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Terminal,
};
use std::{
    fs,
    io::{self, IsTerminal},
    path::PathBuf,
    time::Duration,
};

#[derive(Parser, Debug)]
#[command(name = "palpebra")]
#[command(about = "Stye/chalazion eyelid-bump care-boundary Rust TUI")]
#[command(version)]
struct Cli {
    /// Print a complete demo report (safe in cron/non-TTY)
    #[arg(long)]
    demo: bool,

    /// Built-in scenario: stye, chalazion, urgent, recurrent, uncertain
    #[arg(long, value_name = "NAME")]
    scenario: Option<Scenario>,

    /// Read an EyelidEpisode JSON file and render a report/card
    #[arg(long, value_name = "PATH")]
    input: Option<PathBuf>,

    /// Emit JSON action card instead of human report
    #[arg(long)]
    json: bool,

    /// Launch the interactive TUI when a real terminal is attached
    #[arg(long)]
    tui: bool,

    /// Force a plain text report even when a TTY is attached
    #[arg(long)]
    report: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let episode = load_episode(&cli)?;

    if cli.json {
        let card = classify_episode(&episode);
        println!("{}", serde_json::to_string_pretty(&card)?);
        return Ok(());
    }

    let terminal_available = io::stdout().is_terminal() && io::stdin().is_terminal();
    let should_launch_tui = terminal_available && !cli.report && (cli.tui || !cli.demo);
    if should_launch_tui {
        run_tui(episode)?;
    } else {
        println!("{}", render_report(&episode));
    }
    Ok(())
}

fn load_episode(cli: &Cli) -> Result<EyelidEpisode, Box<dyn std::error::Error>> {
    if let Some(path) = &cli.input {
        let text = fs::read_to_string(path)?;
        return Ok(parse_episode_json(&text)?);
    }
    let scenario = cli.scenario.unwrap_or(if cli.demo {
        Scenario::Stye
    } else {
        Scenario::Stye
    });
    Ok(EyelidEpisode::scenario(scenario))
}

fn run_tui(episode: EyelidEpisode) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let result = draw_loop(&mut terminal, &episode);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn draw_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    episode: &EyelidEpisode,
) -> Result<(), Box<dyn std::error::Error>> {
    let card = classify_episode(episode);
    let steps = card.support_steps.join("\n• ");
    let questions = card.professional_questions.join("\n• ");
    loop {
        terminal.draw(|f| {
            let size = f.size();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(5),
                    Constraint::Length(7),
                    Constraint::Min(8),
                    Constraint::Length(7),
                ])
                .split(size);

            let title = Paragraph::new(vec![
                Line::from(vec![
                    Span::styled(
                        "Palpebra",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(" — eyelid-bump care boundaries"),
                ]),
                Line::from("Conservative education only; not diagnosis or medication guidance."),
                Line::from(
                    "Press q or Esc to exit. In non-TTY mode Palpebra prints this as a report.",
                ),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Safety-first Rust TUI"),
            );
            f.render_widget(title, chunks[0]);

            let lane = Paragraph::new(format!(
                "Lane: {}\nConfidence: {}%\nPattern: {}",
                card.lane, card.confidence, card.pattern_summary
            ))
            .wrap(Wrap { trim: true })
            .block(Block::default().borders(Borders::ALL).title("Action card"));
            f.render_widget(lane, chunks[1]);

            let support = Paragraph::new(format!("• {}", steps))
                .wrap(Wrap { trim: false })
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Support steps and no-force boundaries"),
                );
            f.render_widget(support, chunks[2]);

            let footer = Paragraph::new(format!(
                "Follow-up: {}\nQuestions:\n• {}",
                card.followup_timer, questions
            ))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Clinician follow-up"),
            );
            f.render_widget(footer, chunks[3]);
        })?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                    break;
                }
            }
        }
    }
    Ok(())
}
