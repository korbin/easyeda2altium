use altium::pcb::Library;

use crate::easyeda::types::Ee3dModel;
use crate::error::Result;

use super::footprint::make_model_entry;

pub fn attach_3d_model(
    library: &mut Library,
    ee_model: &Ee3dModel,
    raw_step: Vec<u8>,
) -> Result<()> {
    if library.models.iter().any(|m| m.id == ee_model.uuid) {
        return Ok(());
    }
    let model = make_model_entry(ee_model, raw_step);
    // Altium compares the body's checksum with the embedded model's.
    for body in library
        .components
        .iter_mut()
        .flat_map(|c| c.component_bodies.iter_mut())
        .filter(|b| b.model_id.as_deref() == Some(model.id.as_str()))
    {
        body.model_checksum = model.checksum;
    }
    library.models.push(model);
    Ok(())
}
