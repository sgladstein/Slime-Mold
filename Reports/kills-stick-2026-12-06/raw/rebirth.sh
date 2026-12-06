#!/bin/bash
# The share of the slime killed in a second that was born again that same
# second, over the seconds with 50 or more kills; and births against kills
# from the slime's 35% of its landing to the end. Usage: rebirth.sh LOG...
for F in "$@"; do
  b=$(grep -m1 '^log' "$F" | grep -o 'build=[0-9]*:[0-9a-f]*' | cut -d= -f2)
  awk -v f="$(basename "$F" | cut -c1-16)" -v b="$b" '/^t=/{for(i=1;i<=NF;i++){split($i,a,"="); v[a[1]]=a[2]}; if(!land) land=v["mould"]; t=v["t"]; k=v["killed"]-pk; pk=v["killed"]; bb=v["born"]; if(k>=50){n++; sk+=k; sb+=bb}; if(v["mould"]<0.35*land) low=1; if(low){lk+=k; lb+=bb}} END{printf "%s build=%s end=%ds killed=%d reborn_same_second=%.0f%% (%d seconds of 50+ kills) tail_born=%d tail_killed=%d end_mould=%d\n", f, b, t, v["killed"], 100*sb/sk, n, lb, lk, v["mould"]}' "$F"
done
