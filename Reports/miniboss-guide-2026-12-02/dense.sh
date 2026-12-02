#!/bin/bash
# dense.sh NAME KIND ZOOM T0 T1  : every game step from T0 to T1, -all pictures deleted
cd "$(dirname "$0")"
AT=$(python3 -c "import sys; a,b=float(sys.argv[1]),float(sys.argv[2]); n=int(round((b-a)*15)); print(','.join(f'{a+i/15:.4f}' for i in range(n+1)))" $4 $5)
( while true; do find $1 -name '*-all.png' -delete 2>/dev/null; sleep 3; done ) & DEL=$!
EXTRA="$(cat keys.txt) $EXTRA" ./rig.sh $1 $2 $3 $AT
kill $DEL; find $1 -name '*-all.png' -delete
