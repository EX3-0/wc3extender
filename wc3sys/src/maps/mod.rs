mod handlers;
mod header;
pub mod hooks;
mod state;
mod wts;

use crate::hooks as hook_manager;
use crate::logging;

pub fn init() -> crate::error::Result<()> {
    hook_manager::install(hooks::load_w3i(handlers::load_w3i))?;
    hook_manager::install(hooks::load_doo(handlers::load_doo))?;
    hook_manager::install(hooks::load_map(handlers::load_map))?;
    hook_manager::install(hooks::get_current_editor_build(
        handlers::get_current_editor_build,
    ))?;
    hook_manager::install(hooks::populate_map_list(header::populate_map_list))?;
    hook_manager::install(hooks::parse_wts(wts::parse_wts))?;
    hook_manager::install(hooks::sub_479700(wts::sub_479700))?;

    logging::info("maps: reforged compatibility hooks installed");
    Ok(())
}
