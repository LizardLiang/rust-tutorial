mod lesson;
mod progress;

use clap::{Parser, Subcommand};
use colored::Colorize;
use lesson::LessonManifest;
use progress::Progress;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(name = "rust-tutorial")]
#[command(about = "A CLI for managing Rust tutorial lessons and assignments")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all available lessons and their completion status
    List,
    /// Initialize an assignment for a lesson (creates a working copy)
    Init {
        /// Lesson directory name, e.g. "01_hello_world"
        lesson: String,
    },
    /// Check your assignment against the test cases
    Check {
        /// Lesson directory name, e.g. "01_hello_world"
        lesson: String,
    },
    /// Show a hint for the assignment
    Hint {
        /// Lesson directory name, e.g. "01_hello_world"
        lesson: String,
        /// Hint level (1, 2, 3, ...)
        #[arg(short, long, default_value_t = 1)]
        level: u32,
    },
}

fn project_root() -> PathBuf {
    // Walk up from the executable to find Cargo.toml with [workspace]
    let mut dir = std::env::current_dir().expect("Failed to get current directory");
    loop {
        let cargo_toml = dir.join("Cargo.toml");
        if cargo_toml.exists() {
            let content = std::fs::read_to_string(&cargo_toml).unwrap_or_default();
            if content.contains("[workspace]") {
                return dir;
            }
        }
        if !dir.pop() {
            // Fallback: use current directory
            return std::env::current_dir().expect("Failed to get current directory");
        }
    }
}

fn lessons_dir(root: &Path) -> PathBuf {
    root.join("lessons")
}

fn workspace_dir(root: &Path) -> PathBuf {
    root.join("workspace")
}

fn list_lessons(root: &Path) {
    let lessons_path = lessons_dir(root);
    let progress = Progress::load(root);

    let mut entries: Vec<_> = match std::fs::read_dir(&lessons_path) {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect(),
        Err(_) => {
            eprintln!("{}", "No lessons directory found.".red());
            return;
        }
    };
    entries.sort_by_key(|e| e.file_name());

    if entries.is_empty() {
        println!("{}", "No lessons found.".yellow());
        return;
    }

    println!("{}", "Available Lessons:".bold().underline());
    println!();

    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        let manifest_path = entry.path().join("lesson.toml");
        let status = if progress.is_completed(&name) {
            "[completed]".green()
        } else if workspace_dir(root).join(&name).exists() {
            "[in progress]".yellow()
        } else {
            "[not started]".dimmed()
        };

        if let Ok(manifest) = LessonManifest::load(&manifest_path) {
            println!(
                "  {} {} {} {}",
                name.bold(),
                "-".dimmed(),
                manifest.lesson.name,
                status
            );
            println!(
                "    {} {} | {} {}",
                "Difficulty:".dimmed(),
                manifest.lesson.difficulty,
                "Topics:".dimmed(),
                manifest.lesson.topics.join(", ")
            );
        } else {
            println!("  {} {}", name.bold(), status);
        }
    }
}

fn init_lesson(root: &Path, lesson: &str) {
    let source = lessons_dir(root).join(lesson).join("assignment");
    let target = workspace_dir(root).join(lesson);

    if !source.exists() {
        eprintln!(
            "{} Lesson '{}' not found or has no assignment.",
            "Error:".red().bold(),
            lesson
        );
        std::process::exit(1);
    }

    if target.exists() {
        println!(
            "{} Assignment '{}' already initialized at {}",
            "Info:".blue().bold(),
            lesson,
            target.display()
        );
        println!("  Delete the workspace directory to re-initialize.");
        return;
    }

    // Copy assignment template to workspace
    copy_dir_recursive(&source, &target).expect("Failed to copy assignment template");

    println!(
        "{} Initialized assignment '{}' at {}",
        "Success:".green().bold(),
        lesson,
        target.display()
    );
    println!();
    println!("  Next steps:");
    println!("    1. Read the lecture:    lessons/{}/lecture.md", lesson);
    println!("    2. Edit your solution:  workspace/{}/src/lib.rs", lesson);
    println!(
        "    3. Check your work:     rust-tutorial check {}",
        lesson
    );
}

fn check_lesson(root: &Path, lesson: &str) {
    let workspace_path = workspace_dir(root).join(lesson);

    if !workspace_path.exists() {
        eprintln!(
            "{} Assignment '{}' not initialized. Run `rust-tutorial init {}` first.",
            "Error:".red().bold(),
            lesson,
            lesson
        );
        std::process::exit(1);
    }

    println!(
        "{} Checking assignment '{}'...",
        "Running:".blue().bold(),
        lesson
    );
    println!();

    let output = std::process::Command::new("cargo")
        .arg("test")
        .current_dir(&workspace_path)
        .output();

    match output {
        Ok(result) => {
            let stdout = String::from_utf8_lossy(&result.stdout);
            let stderr = String::from_utf8_lossy(&result.stderr);

            if result.status.success() {
                println!("{}", stdout);
                println!(
                    "{} All tests passed for '{}'!",
                    "Success:".green().bold(),
                    lesson
                );

                // Mark as completed
                let mut progress = Progress::load(root);
                progress.mark_completed(lesson);
                progress.save(root);

                println!(
                    "  {} Lesson marked as completed.",
                    "Progress:".blue().bold()
                );
            } else {
                // Show test output with failure details
                if !stderr.is_empty() {
                    println!("{}", stderr);
                }
                if !stdout.is_empty() {
                    println!("{}", stdout);
                }
                println!();
                println!(
                    "{} Some tests failed for '{}'. Keep trying!",
                    "Failed:".red().bold(),
                    lesson
                );
                println!(
                    "  Use `rust-tutorial hint {}` if you need help.",
                    lesson
                );
            }
        }
        Err(e) => {
            eprintln!(
                "{} Failed to run cargo test: {}",
                "Error:".red().bold(),
                e
            );
            eprintln!("  Make sure Rust is installed and cargo is in your PATH.");
            std::process::exit(1);
        }
    }
}

fn show_hint(root: &Path, lesson: &str, level: u32) {
    let lesson_path = lessons_dir(root).join(lesson);
    let manifest_path = lesson_path.join("lesson.toml");

    let manifest = match LessonManifest::load(&manifest_path) {
        Ok(m) => m,
        Err(_) => {
            eprintln!(
                "{} Lesson '{}' not found.",
                "Error:".red().bold(),
                lesson
            );
            std::process::exit(1);
        }
    };

    let hints = &manifest.lesson.hints;
    if hints.is_empty() {
        println!("{} No hints available for this lesson.", "Info:".blue().bold());
        return;
    }

    let level = level as usize;
    if level == 0 || level > hints.len() {
        println!(
            "{} Available hint levels: 1-{}",
            "Info:".blue().bold(),
            hints.len()
        );
        return;
    }

    println!(
        "{} Hint {}/{}:",
        "Hint:".yellow().bold(),
        level,
        hints.len()
    );
    println!();
    println!("  {}", hints[level - 1]);
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            std::fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    let root = project_root();

    match cli.command {
        Commands::List => list_lessons(&root),
        Commands::Init { lesson } => init_lesson(&root, &lesson),
        Commands::Check { lesson } => check_lesson(&root, &lesson),
        Commands::Hint { lesson, level } => show_hint(&root, &lesson, level),
    }
}
