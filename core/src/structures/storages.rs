trait StorageType {
    fn storage_type(&self) -> &str;
}

struct Drive;
struct Cloud;

impl StorageType for Drive {
    fn storage_type(&self) -> &str { "Drive" }
}

impl StorageType for Cloud {
    fn storage_type(&self) -> &str { "Cloud" }
}