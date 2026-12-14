use std::io::{self, Write};

struct Student {
    name: String,
    id: String,
    course: String,
}

fn prompt(label: &str) -> io::Result<String> {
    loop {
        print!("{label}: ");
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let value = line.trim();
        if !value.is_empty() {
            return Ok(value.to_string());
        }
        println!("Please enter a value.");
    }
}

fn find_student<'a>(students: &'a [Student], id: &str) -> Option<&'a Student> {
    students.iter().find(|student| student.id.eq_ignore_ascii_case(id))
}

fn add_student(students: &mut Vec<Student>) -> io::Result<()> {
    let name = prompt("Name")?;
    let id = prompt("Student ID")?;
    if find_student(students, &id).is_some() {
        println!("That ID already exists. No student added.");
        return Ok(());
    }
    let course = prompt("Course")?;
    students.push(Student { name, id, course });
    println!("Student added.");
    Ok(())
}

fn display(student: &Student) {
    println!("Name: {} | ID: {} | Course: {}", student.name, student.id, student.course);
}

fn run() -> io::Result<()> {
    let mut students = Vec::new();
    loop {
        println!("\nStudent records\n1. Add student\n2. Display all\n3. Search by ID\n4. Exit");
        match prompt("Choice")?.as_str() {
            "1" => add_student(&mut students)?,
            "2" => {
                if students.is_empty() {
                    println!("No students yet.");
                }
                for student in &students {
                    display(student);
                }
            }
            "3" => {
                let id = prompt("Student ID")?;
                match find_student(&students, &id) {
                    Some(student) => display(student),
                    None => println!("Student not found."),
                }
            }
            "4" => return Ok(()),
            _ => println!("Choose a number from 1 to 4."),
        }
    }
}

fn main() -> io::Result<()> {
    if let Err(error) = run() {
        if error.kind() != io::ErrorKind::UnexpectedEof {
            return Err(error);
        }
    }
    println!("Goodbye!");
    Ok(())
}
