use std::io;
use std::fs::{File, OpenOptions};
use std::io::{Write, BufRead, BufReader};

struct Note {
    content: String,
}

fn main() {
    let mut notes: Vec<Note> = Vec::new();

    loop {
        println!("\n--- Notes Manager ---");
        println!("1. Add Note");
        println!("2. View Notes");
        println!("3. Save Notes");
        println!("4. Load Notes");
        println!("5. Exit");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => add_note(&mut notes),
            "2" => view_notes(&notes),
            "3" => save_notes(&notes),
            "4" => load_notes(&mut notes),
            "5" => break,
            _ => println!("Invalid option"),
        }
    }
}

fn add_note(notes: &mut Vec<Note>) {
    println!("Enter your note:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    notes.push(Note {
        content: input.trim().to_string(),
    });

    println!("Note added!");
}

fn view_notes(notes: &Vec<Note>) {
    if notes.is_empty() {
        println!("No notes available.");
    } else {
        for (i, note) in notes.iter().enumerate() {
            println!("{}: {}", i + 1, note.content);
        }
    }
}

fn save_notes(notes: &Vec<Note>) {
    let mut file = File::create("notes.txt").unwrap();

    for note in notes {
        writeln!(file, "{}", note.content).unwrap();
    }

    println!("Notes saved to file.");
}

fn load_notes(notes: &mut Vec<Note>) {
    let file = match OpenOptions::new().read(true).open("notes.txt") {
        Ok(file) => file,
        Err(_) => {
            println!("No saved notes found.");
            return;
        }
    };

    let reader = BufReader::new(file);

    notes.clear();

    for line in reader.lines() {
        notes.push(Note {
            content: line.unwrap(),
        });
    }

    println!("Notes loaded.");
}