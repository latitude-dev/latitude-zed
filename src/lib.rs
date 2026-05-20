use zed_extension_api::{self as zed, ContextServerId, Result};

struct LatitudeExtension;

impl zed::Extension for LatitudeExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &zed::Project,
    ) -> Result<zed::Command> {
        Ok(zed::Command {
            command: "npx".to_string(),
            args: vec![
                "-y".to_string(),
                "mcp-remote".to_string(),
                "https://api.latitude.so/v1/mcp".to_string(),
            ],
            env: vec![],
        })
    }
}

zed::register_extension!(LatitudeExtension);
