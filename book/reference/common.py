"""Shared helpers for the book reference scripts: CSV output into book/reference/out/."""
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")


def fmt(x):
    if isinstance(x, (str, int)) and not isinstance(x, bool):
        return str(x)
    return repr(float(x))


def write_csv(name, header, rows, text_cols=0):
    """Write rows (iterables) with a header; the first `text_cols` columns are written verbatim."""
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, name), "w") as f:
        f.write(",".join(header) + "\n")
        for r in rows:
            r = list(r)
            f.write(",".join([str(c) for c in r[:text_cols]] + [fmt(c) for c in r[text_cols:]]) + "\n")


def upward_crossings(t, y, level):
    """Interpolated times where y rises through level (y[k-1] < level <= y[k])."""
    return [t[k - 1] + (t[k] - t[k - 1]) * (level - y[k - 1]) / (y[k] - y[k - 1])
            for k in range(1, len(y)) if y[k - 1] < level <= y[k]]
