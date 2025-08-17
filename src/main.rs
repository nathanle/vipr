use std::process::Command;

fn main() {
    let output = Command::new("xbps-install")
        .arg("--memory-sync")
        .arg("--dry-run")
        .arg("--update")
        .output()
        .expect("failed to execute process");

    if output.status.success() {
        if String::from_utf8_lossy(&output.stdout) == "" {
            println!("No updates available");
        } else {
            println!("count: {}", String::from_utf8_lossy(&output.stdout).lines().count());
            println!("{}", String::from_utf8_lossy(&output.stdout));
        }
    } else {
        eprintln!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        eprintln!("command exited with error status: {}", output.status);
    }
}
