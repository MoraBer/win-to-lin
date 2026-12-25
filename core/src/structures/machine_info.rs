use std::{
    env::consts::OS,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct MachineInfo {
    pub operative_system: String,
    pub directories: DefaultDirectories,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DefaultDirectories {
    pub documents: String,
    pub downloads: String,
    pub pictures: String,
    pub video: String,
    pub audio: String,
    pub desktop: String,
    pub template: String,
}

impl MachineInfo {
    pub fn new() -> Self {
        MachineInfo {
            operative_system: OS.to_string(),
            directories: DefaultDirectories {
                documents: obtain_last_string(dirs::document_dir()),
                downloads: obtain_last_string(dirs::download_dir()),
                pictures: obtain_last_string(dirs::picture_dir()),
                video: obtain_last_string(dirs::video_dir()),
                audio: obtain_last_string(dirs::audio_dir()),
                desktop: obtain_last_string(dirs::desktop_dir()),
                template: obtain_last_string(dirs::template_dir()),
            },
        }
    }

    pub fn write_into(&self, path_to_write: &Path) -> Result<(), Box<dyn Error>> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path_to_write, content)?;
        Ok(())
    }

    pub fn get_from(path_to_read: &Path) -> Result<Self, Box<dyn Error>> {
        let content = fs::read_to_string(path_to_read)?;
        let machine_info: MachineInfo = toml::from_str(&content)?;
        Ok(machine_info)
    }
}

impl Default for MachineInfo {
    fn default() -> Self {
        Self::new()
    }
}

fn obtain_last_string(pathbuf: Option<PathBuf>) -> String {
    pathbuf
        .unwrap_or_default()
        .iter()
        .next_back()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod machine_info_test {
    use super::*;
    use std::env::temp_dir;

    #[test]
    fn obtain_machine_info_from_file() {
        let tmp = temp_dir();
        let contents = "
operative_system = \"Windows\"

[directories]
documents = \"Documents\"
downloads = \"Downloads\"
pictures = \"Pictures\"
video = \"Videos\"
audio = \"Music\"
desktop = \"Desktop\"
template = \"Documents/Templates\"
            ";
        fs::write(tmp.join("sample.toml"), contents).unwrap();

        MachineInfo::get_from(&tmp.join("sample.toml")).unwrap();
    }

    #[test]
    fn write_machine_info_into_file() {
        let tmp = temp_dir();
        let sample = tmp.join("sample.toml");

        let machine_info = MachineInfo::new();
        machine_info.write_into(&sample).unwrap();
        assert!(sample.exists());

        let content = fs::read_to_string(sample).unwrap();
        assert!(!content.is_empty());
    }
}
