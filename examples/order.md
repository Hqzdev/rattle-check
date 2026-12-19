# Two contracts for the same list operation

The requirement is to return the input sequence unchanged. Inputs are finite lists of signed integers. No foreign calls or mutation are allowed.

| Snapshot | Admissible inputs | Guarantee on return | Evidence |
| --- | --- | --- | --- |
| A | All lists | Output equals input as a sequence | Specification only |
| B | All lists | Output has the same length as input | Specification only |

Review the change in guarantees. Give a witness if one exists, then inventory the evidence for each version.
