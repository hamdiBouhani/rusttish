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

// Definition of `Box<T>`:
// `Box<T>` is an owning smart pointer that stores a value of type `T` on the
// heap instead of directly on the stack.  When the `Box` is dropped, Rust
// automatically drops `T` and frees the heap memory.
//
// `dyn Error` means "some concrete type that implements the `Error` trait."
// Therefore, `Box<dyn Error>` owns a heap-allocated error while allowing
// callers to treat different concrete error types uniformly.
fn run() -> Result<(), Box<dyn Error>> {
    // Return success or any boxed standard error.
    let mut args = env::args_os().skip(1); // Iterate over OS-native arguments, skipping the program name.
    let path = args // Start retrieving the required input path.
        .next() // Get the next argument, if one was supplied.
        .map(PathBuf::from) // Convert the OS string into an owned path.
        .ok_or_else(usage_error)?; // Turn missing input into the boxed helper error; ? returns it from run.
    if args.next().is_some() {
        // Reject any additional argument.
        return Err(
            // Return an error instead of silently ignoring extra input.
            usage_error(), // Build a boxed usage error through the helper.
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

fn usage_error() -> Box<dyn Error> {
    // Create a concrete standard-library I/O error.
    let error = io::Error::new(io::ErrorKind::InvalidInput, "usage: rusttish <log-file>");
    // Convert the concrete error into a heap-owned trait object.
    let boxed_error: Box<dyn Error> = Box::new(error);
    // Return the boxed error through the common `Error` interface.
    boxed_error
} // End the boxed-error helper.
