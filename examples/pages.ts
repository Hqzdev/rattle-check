// Return the number of pages needed for n records, with no empty pages.
// n is an integer in [0, 30]. The page size k is an integer in [1, 6].
// rattle-check: pages 30 6
export function pages(n: number, k: number) {
    return Math.floor(n / k) + 1
}
