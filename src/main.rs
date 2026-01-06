use clap::Parser;
use maud::{DOCTYPE, Markup, html};
use pulldown_cmark::{Options, Parser as MarkdownParser, html};
use std::{fs, path::PathBuf};

#[derive(Parser, Debug)]
#[command(about = "markdown to html")]  

struct Args {
    //Input markdown file path 
    #[arg(long, short)]
    input: PathBuf,
    //output markdown file path 
    #[arg(long, short)]
    output: Option<PathBuf>,
}

//function to create the new file of html document
fn render_html_page(content: &str) -> Markup {
    html! {
        (DOCTYPE)
        html {
            head {
                meta charset = "utf-8";
                title {"Markdown to HTML Output"}
            }
            body {
                (maud::PreEscaped(content.to_string()))
            }
        }
    }
}

fn main(){
    let args = Args::parse();

    //read the input file and converted into string 
    let markdown_input = fs::read_to_string(&args.input).expect("fail to read the path");
    
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = MarkdownParser::new_ext(&markdown_input, options);

    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    //calling funtion to create the output 
    let full_html_output = render_html_page(&html_output).into_string();

    match &args.output {
        Some(path) => fs::write(path, full_html_output).expect("failed to read the path"),
        None => println!("path not provided"),

    }
}