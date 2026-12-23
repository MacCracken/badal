// truth.cpp — the exact mathematics of every badal function, by which the port is judged (ADR 002).
//
//     g++ -O2 -std=c++20 -pthread -o build/truth scripts/oracle/truth*.cpp -lmpfr -lgmp
//
// Each function's formula is written here from docs/architecture/math.md and the sources it cites, in 500-bit MPFR. Nothing is taken from
// src/ or from the Rust crate, and an integral, a root or a differential equation is solved by another method than the port's.
#include "harness.hpp"

void register_td();
void register_air();
void register_lift();
void register_sun();
void register_grid();

int main(int argc, char **argv) {
    mpfr_set_default_prec(BITS);
    register_td();
    register_air();
    register_lift();
    register_sun();
    register_grid();
    return harness(argc, argv);
}
