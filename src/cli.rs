use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "brain-train")]
#[command(about = "A brain training game with quizzes", long_about = None)]
pub struct Args {
    /// Number of random quizzes to show
    #[arg(short, long)]
    pub random: Option<usize>,

    /// Filter quizzes by category
    #[arg(short, long)]
    pub category: Option<String>,

    /// Show statistics only
    #[arg(short, long, default_value_t = false)]
    pub stats: bool,
}

impl Args {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
