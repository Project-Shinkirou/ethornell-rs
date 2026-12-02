use super::{boundary, failure};
use ethornell_archive::{ResourceBudget, dsc_decode_with_limits};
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
        if operation != "decode-dsc-v1" {
            return Err(failure(UNSUPPORTED, "unknown patch operation"));
        }
        let parameters = unsafe { parameters.as_slice(MAX_PATCH_PARAMETERS_BYTES) }
            .map_err(|status| failure(status, "invalid patch parameters"))?;
        if parameters != b"{}" {
            return Err(failure(
                INVALID_ARGUMENT,
                "DSC decode accepts no parameters",
            ));
        }
        let write = write.ok_or_else(|| failure(INVALID_ARGUMENT, "missing patch output sink"))?;
        let packed = unsafe { input.as_slice(MAX_RESOURCE_BYTES) }
            .map_err(|status| failure(status, "invalid packed resource"))?;
        let limits = ResourceBudget {
            max_packed_bytes: MAX_RESOURCE_BYTES as u64,
            max_decoded_bytes: MAX_RESOURCE_BYTES as u64,
            ..ResourceBudget::default()
        };
        let decoded = dsc_decode_with_limits(packed, limits)
            .map_err(|error| failure(INVALID_ARGUMENT, &error.to_string()))?;
        let status = unsafe { write(context, Bytes::new(&decoded)) };
        if status != OK {
            return Err(failure(status, "patch output sink rejected the resource"));
        }
        Ok(())
    })
}

pub(super) static TABLE: PatchTransformV1 = PatchTransformV1 {
    header: PatchTransformV1::HEADER,
    transform: Some(transform),
};
