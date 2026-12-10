#!/bin/bash
rsync -a --delete --exclude SimTut.html /mnt/c/code/BioNet-tut-u12/tutorial/ dn1:code/BioNet-tut-u12/tutorial/
ssh dn1 "bash -c 'cd ~/code/BioNet-tut-u12 && T=~/code/targets/BioNet-tut-u12-test/release && nice -n 5 \$T/tutcheck --root . --julia ~/.juliaup/bin/julia --codegen ~/code/targets/BioNet-tut-u12-test/debug/bionet-codegen-julia $*'" 2>&1 | grep -v -E '^\[engine|^\s*$'
