# Possession 1.2

Possession has a 1,200-tick base cooldown. At attachment and every 60 ticks afterward, Maiden deals raw magic skill damage equal to 1% of the host’s maximum HP, rounded down to whole damage with a minimum of one. The drain ends when she detaches. Over the full ten seconds, the host can take ten packets, subject to the game’s normal mitigation and damage rules.

If the possessed host dies, the engine’s kill log determines whether Maiden earned a kill or assist. A credited takedown removes 90% of the cooldown remaining at confirmation, rounded down to whole ticks. The death and the takedown must match the host’s side and lane. The refund is consumed once and allows for the engine publishing the kill log after the host’s death becomes visible.

A TFM2 0.8.0 Exhibition trace on a host with 2,200 max HP recorded ten 22-point raw magic packets spaced 60 ticks apart. The host survived, and the cast expired normally.

A subsequent 5v5 diagnostic run set up two lethal cases. Maiden’s kill reduced the remaining cooldown from 1,119 to 112 ticks. The second host died to an ally after receiving Maiden’s drain, and the assist reduced the remaining cooldown from 1,099 to 110 ticks. The kill log arrived one tick after each visible death. A later cast reached ten ticks of damage and expired with the host alive and no refund.

The ZIP contains the standard DLL. The health setup and forced ally finisher were limited to the diagnostic build. [Match-view trace](evidence/possession-1.2-match.txt)
