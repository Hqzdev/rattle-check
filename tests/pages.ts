import { pages } from "../examples/pages.ts"

const rows = []
for (let k = 1; k <= 6; k++) {
    let failures = 0, control = 0
    for (let n = 0; n <= 30; n++) {
        let expected = 0
        for (let i = 0; i < n; i += k) expected++
        failures += Number(pages(n, k) !== expected)
        control += Number(Math.ceil(n / k) !== expected)
    }
    rows.push([k, failures, control])
}
console.log(JSON.stringify(rows))
