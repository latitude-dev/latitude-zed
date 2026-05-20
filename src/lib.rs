use std::env;

use zed_extension_api::{self as zed, Command, ContextServerId, Project, Result};

const PACKAGE_NAME: &str = "mcp-remote";
const PACKAGE_BIN: &str = "node_modules/mcp-remote/dist/proxy.js";
const MCP_URL: &str = "https://api.latitude.so/v1/mcp";

struct LatitudeExtension;

impl zed::Extension for LatitudeExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Command> {
        let latest_version = zed::npm_package_latest_version(PACKAGE_NAME)?;
        let installed_version = zed::npm_package_installed_version(PACKAGE_NAME)?;
        if installed_version.as_deref() != Some(latest_version.as_ref()) {
            zed::npm_install_package(PACKAGE_NAME, &latest_version)?;
        }

        let proxy_path = env::current_dir()
            .map_err(|err| err.to_string())?
            .join(PACKAGE_BIN);

        Ok(Command {
            command: zed::node_binary_path()?,
            args: vec![
                proxy_path.to_string_lossy().to_string(),
                MCP_URL.to_string(),
            ],
            env: vec![],
        })
    }
}

zed::register_extension!(LatitudeExtension);
