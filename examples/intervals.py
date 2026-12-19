"""Merge closed integer intervals. Touching endpoints overlap."""


def merge(intervals, *, fixed=False):
    result = []
    for left, right in sorted(intervals):
        if not result or left > result[-1][1]:
            result.append([left, right])
        else:
            previous = result[-1][1]
            result[-1][1] = max(previous, right) if fixed else right
    return result
