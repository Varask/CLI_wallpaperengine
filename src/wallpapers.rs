use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Wallpaper {
    pub id: String,
    pub title: String,
}


pub fn workshop_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".steam/steam/steamapps/workshop/content/431960")
}

pub fn list() -> Vec<Wallpaper> {
    let dir = workshop_dir();
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };

    let mut wallpapers: Vec<Wallpaper> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            let title = read_title(&e.path());
            Wallpaper { id, title }
        })
        .collect();

    wallpapers.sort_by(|a, b| a.title.cmp(&b.title));
    wallpapers
}

fn read_title(path: &std::path::Path) -> String {
    let json_path = path.join("project.json");
    let Ok(data) = fs::read(&json_path) else {
        return String::new();
    };
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&data) else {
        return String::new();
    };
    v["title"].as_str().unwrap_or("").trim().to_string()
}
