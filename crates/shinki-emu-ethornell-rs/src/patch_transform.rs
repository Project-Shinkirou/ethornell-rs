use super::{boundary, failure};
use ethornell_vm::archive::{ResourceBudget, dsc_decode_with_limits};
use ethornell_vm::script::bcs::parse_bcs;
use shinki_emu_abi::*;
use std::ffi::c_void;

const MAX_RESOURCE_BYTES: usize = 64 * 1024 * 1024;

unsafe extern "C" fn transform(
    operation: Bytes,
    input: Bytes,
    parameters: Bytes,
    context: *mut c_void,
    write: Option<PatchWrite>,
    error: *mut Error,
) -> Status {
    boundary(error, || {
        let operation = unsafe { operation.text(MAX_PATCH_OPERATION_BYTES) }
            .map_err(|status| failure(status, "invalid patch operation"))?;
        let parameters = unsafe { parameters.as_slice(MAX_PATCH_PARAMETERS_BYTES) }
            .map_err(|status| failure(status, "invalid patch parameters"))?;
        if parameters != b"{}" {
            return Err(failure(
                INVALID_ARGUMENT,
                "archive and script transforms accept no parameters",
            ));
        }
        let write = write.ok_or_else(|| failure(INVALID_ARGUMENT, "missing patch output sink"))?;
        let packed = unsafe { input.as_slice(MAX_RESOURCE_BYTES) }
            .map_err(|status| failure(status, "invalid packed resource"))?;
        let decoded = match operation {
            "decode-dsc-v1" => {
                let limits = ResourceBudget {
                    max_packed_bytes: MAX_RESOURCE_BYTES as u64,
                    max_decoded_bytes: MAX_RESOURCE_BYTES as u64,
                    ..ResourceBudget::default()
                };
                dsc_decode_with_limits(packed, limits)
                    .map_err(|error| failure(INVALID_ARGUMENT, &error.to_string()))?
            }
            "bcs-string-references-v1" => bcs_string_references(packed)
                .ok_or_else(|| failure(INVALID_ARGUMENT, "invalid BCS string references"))?,
            _ => return Err(failure(UNSUPPORTED, "unknown patch operation")),
        };
        let status = unsafe { write(context, Bytes::new(&decoded)) };
        if status != OK {
            return Err(failure(status, "patch output sink rejected the resource"));
        }
        Ok(())
    })
}

/// A little-endian body offset followed by pairs of operand and string file offsets.
fn bcs_string_references(bytes: &[u8]) -> Option<Vec<u8>> {
    let program = parse_bcs(bytes)?;
    let mut output = Vec::new();
    output.extend_from_slice(&(program.code_start as u32).to_le_bytes());
    for command in program.commands {
        for string in command.string_refs {
            if output.len() + 8 > MAX_RESOURCE_BYTES {
                return None;
            }
            let operand = command.file_offset + std::mem::size_of::<u32>();
            let relative = string.offset.checked_sub(program.code_start as u32)?;
            if bytes.get(operand..operand + 4)? != relative.to_le_bytes() {
                return None;
            }
            output.extend_from_slice(&(operand as u32).to_le_bytes());
            output.extend_from_slice(&string.offset.to_le_bytes());
        }
    }
    Some(output)
}

pub(super) static TABLE: PatchTransformV1 = PatchTransformV1 {
    header: PatchTransformV1::HEADER,
    transform: Some(transform),
};
