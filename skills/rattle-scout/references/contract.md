# Contract design

For each operation name the input domain, old state, result, new state and permitted effects. Separate caller responsibilities from errors the function must handle. Give a valid input, an invalid input and an allowed boundary. Reject preconditions that simply exclude the interesting failure.

Express an independent relation rather than copying algorithm steps. For sorting, require both order and preservation of multiplicities. An empty array is sorted but loses all elements of a nonempty input. Include overflow, aliasing, mutation, termination and error behavior where relevant. Identify the smallest set of assumptions needed.

For every proposed condition identify the supporting user rule, caller or test. Label guesses. Check that at least one call satisfies the preconditions and at least one plausible wrong answer fails the postconditions.
