use std::error::Error;

pub fn app() {
    let apps = list_apps();
}

fn list_apps() -> Result<Vec<String>, Box<dyn Error>> {
    let apps: Vec<String> = installed::list()?
        .map(|a| a.name().to_string().to_lowercase())
        .filter(|a| !a.contains("windows") && !a.contains("microsoft"))
        .collect();

    for a in &apps {
        println!("{a}")
    }

    println!("Size = {}", &apps.len());
    Ok(apps)
}

fn create_app_list(apps: Vec<String>) -> Result<(), Box<dyn Error>> {
    Ok(())
}
