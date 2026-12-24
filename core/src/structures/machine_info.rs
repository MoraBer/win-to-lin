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
    pub documents: PathBuf,
    pub downloads: PathBuf,
    pub pictures: PathBuf,
    pub video: PathBuf,
    pub audio: PathBuf,
    pub desktop: PathBuf,
    pub preference: PathBuf,
    pub template: PathBuf,
}

impl MachineInfo {
    pub fn new() -> Self {
        MachineInfo {
            operative_system: OS.to_string(),
            directories: DefaultDirectories {
                documents: dirs::document_dir().unwrap_or_default(),
                downloads: dirs::download_dir().unwrap_or_default(),
                pictures: dirs::picture_dir().unwrap_or_default(),
                video: dirs::video_dir().unwrap_or_default(),
                audio: dirs::audio_dir().unwrap_or_default(),
                desktop: dirs::desktop_dir().unwrap_or_default(),
                preference: dirs::preference_dir().unwrap_or_default(),
                template: dirs::template_dir().unwrap_or_default(),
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

#[cfg(test)]
mod machine_info_test {
    use std::env::temp_dir;

    use super::*;

    #[test]
    fn obtain_machine_info() {
        let tmp = temp_dir();
        let contents = "
operative_system = \"Windows\"

[directories]
documents = \"C:/Users/polete/Documents\"
downloads = \"C:/Users/polete/Downloads\"
pictures = \"C:/Users/polete/Pictures\"
video = \"C:/Users/polete/Videos\"
audio = \"C:/Users/polete/Music\"
desktop = \"C:/Users/polete/Desktop\"
preference = \"C:/Users/polete/AppData/Roaming\"
template = \"C:/Users/polete/Documents/Templates\"
            ";
        fs::write(&tmp, contents).unwrap();

        MachineInfo::get_from(&tmp).unwrap();
    }
}
