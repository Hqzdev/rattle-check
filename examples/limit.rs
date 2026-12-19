// Return the smaller of the requested and available quantities.
pub fn take(request: u32, available: u32) -> u32 {
    if request < available {
        request
    } else {
        available
    }
}
