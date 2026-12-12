use std::io::Read;

fn main() {
    let executable = std::env::current_exe().unwrap();
    let dir = executable.parent().unwrap();
    let config = dir.join("fixture-body");
    if !config.exists() {
        return;
    }
    let body = std::fs::read_to_string(config).unwrap();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if executable.file_stem().unwrap() == "amp" {
        let n = (0..)
            .find(|n| !dir.join(format!("args.{n}")).exists())
            .unwrap();
        std::fs::write(dir.join(format!("args.{n}")), args.join("\n") + "\n").unwrap();
        let mut input = String::new();
        std::io::stdin().read_to_string(&mut input).unwrap();
        std::fs::write(dir.join(format!("stdin.{n}")), input).unwrap();
        if body.starts_with("cat ") {
            let name = body
                .split('/')
                .next_back()
                .unwrap()
                .replace("$n", &n.to_string());
            print!("{}", std::fs::read_to_string(dir.join(name)).unwrap());
            return;
        }
    } else if body.starts_with("printf ") {
        std::fs::write(dir.join("args.txt"), args.join("\n") + "\n").unwrap();
    }
    if body.contains("sleep 30") {
        std::thread::sleep(std::time::Duration::from_secs(30));
    } else if body.contains("Please run /login") {
        eprintln!("Please run /login");
        std::process::exit(1);
    } else if body.contains("No API key found") {
        eprintln!("No API key found. Run `amp login` first.");
        std::process::exit(1);
    } else if body.contains("multiplayer thread") {
        eprintln!(
            "Error: A multiplayer thread can only start new threads that are multiplayer too"
        );
        std::process::exit(1);
    } else if let Some(start) = body.find("echo '") {
        let value = &body[start + 6..];
        print!("{}", value.split('\'').next().unwrap());
    }
}
