# Bootstrap

Created by Barrett Breshears.

This folder contains temporary implementation machinery used to run Objective
Oxide while the self-hosted compiler is built in `compiler/ooxc.oox`.

Do not put language-facing APIs here. New language features should start in
`.oox` or `.ooxh` files, then receive only the minimum bootstrap support needed
to execute them.
