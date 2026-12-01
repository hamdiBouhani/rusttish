use std::env; // Provides access to command-line arguments.
use std::error::Error; // The standard trait implemented by error types.
use std::io; // Provides standard I/O errors used for invalid arguments.
use std::path::PathBuf; // An owned, platform-aware filesystem path.

fn main() {
    // The executable's entry point; it returns no value.
    if let Err(error) = run() {
        // Match the Result: continue on success, handle the error otherwise.
        eprintln!("error: {error}"); // Print the error to stderr for the user.
        std::process::exit(1); // End the process with a non-zero failure status.
    } // End the error-handling branch.
} // End the entry point.

fn run() -> Result<(), Box<dyn Error>> {
    // Return success or any boxed standard error.
    let mut args = env::args_os().skip(1); // Iterate over OS-native arguments, skipping the program name.
    let path =
        args // Start retrieving the required input path.
            .next() // Get the next argument, if one was supplied.
            .map(PathBuf::from) // Convert the OS string into an owned path.
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "usage: rusttish <log-file>")
            })?; // Turn missing input into an error; ? returns it from run.
    if args.next().is_some() {
        // Reject any additional argument.
        return Err(
            // Return an error instead of silently ignoring extra input.
            io::Error::new(io::ErrorKind::InvalidInput, "usage: rusttish <log-file>").into(), // Convert the I/O error into the boxed error return type.
        ); // Finish returning the invalid-arguments error.
    } // End the argument-count check.

    let input = std::fs::read_to_string(path)?; // Read UTF-8 file contents into an owned String; ? propagates I/O errors.
    let entries = rusttish::parse_entries(&input)?; // Parse borrowed log entries; they refer to input, and ? propagates parse errors.
    let summary = rusttish::summarize(&entries); // Count the entries by level and store the result.

    println!("Entries: {}", summary.total); // Print the total number of parsed entries.
    println!("DEBUG:   {}", summary.debug); // Print the DEBUG count.
    println!("INFO:    {}", summary.info); // Print the INFO count.
    println!("WARN:    {}", summary.warn); // Print the WARN count.
    println!("ERROR:   {}", summary.error); // Print the ERROR count.

    Ok(()) // Return the success variant of Result; () means there is no success value.
} // End run.
