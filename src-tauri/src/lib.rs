use std::fs;
use tauri::Manager;

// Command to save data to a local file
#[tauri::command]
fn save_data(app: tauri::AppHandle, data: String) -> Result<String, String> {
    // Resolve the app data directory (e.g., ~/Library/Application Support/com.habittracker.app/ on Mac)
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?;
    
    // Ensure the directory exists
    if !path.exists() {
        fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    }

    let file_path = path.join("habits.json");
    
    // Write the string data to the file
    fs::write(&file_path, data).map_err(|e| e.to_string())?;
    
    Ok("Saved successfully".to_string())
}

// Command to load data from the local file
#[tauri::command]
fn load_data(app: tauri::AppHandle) -> Result<String, String> {
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let file_path = path.join("habits.json");

    // If file doesn't exist, return empty JSON array
    if !file_path.exists() {
        return Ok("[]".to_string());
    }

    // Read and return content
    let content = fs::read_to_string(file_path).map_err(|e| e.to_string())?;
    Ok(content)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![save_data, load_data])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}