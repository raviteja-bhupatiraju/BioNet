"""Regenerate every oracle CSV in book/reference/out/ (python3 run_all.py; needs numpy)."""
import ch2_if_izh
import ch4_hh
import ch5_cable
import ch6_compartments
import ch7_dynamics


def main():
    return {m.__name__: m.main() for m in (ch2_if_izh, ch4_hh, ch5_cable, ch6_compartments, ch7_dynamics)}


if __name__ == "__main__":
    main()
