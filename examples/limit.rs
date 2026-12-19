// Return the smaller of the requested and available quantities.
// rattle-check: min 32 32
pub fn take(request: u32, available: u32) -> u32 {
    if request < available {
        request
    } else {
        available
    }
}
