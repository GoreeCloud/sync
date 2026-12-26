#!/usr/bin/env bash
# Changes the network during a transfer, sends only through a relay of our own, and fills a disk.
# Everything happens in private networks of this script. The real network is not touched, and no root is needed.
# Usage: networks.sh <sync-proof> <work folder> [<iroh-relay>]
# SPDX-License-Identifier: Apache-2.0
set -u
if [ -z "${SYNC_INSIDE:-}" ]; then SYNC_INSIDE=1 exec unshare -Urnm --mount-proc -pf "$0" "$(realpath "$1")" "$(realpath "$2")" "${3:+$(realpath "$3")}"; fi
EXE=$1; W=$2/sync-proof-net; RELAY=${3:-}; bad=0
rm -rf "$W"; mkdir -p "$W/in" "$W/small"
say() { if [ "$1" = 0 ]; then echo "PASS $2"; else echo "FAIL $2"; bad=1; fi; }
ns() { unshare -n sleep 100000 & eval "$1=$!"; sleep .3; nsenter -t "${!1}" -n ip link set lo up; }
ip link set lo up
ns A; ns B; ns R
in_() { local p=$1; shift; nsenter -t "$p" -n "$@"; }
wire() { ip link add "$1" type veth peer name "$2"; ip link set "$1" netns "$3"; ip link set "$2" netns "$4"; in_ "$3" ip addr add "$5" dev "$1"; in_ "$3" ip link set "$1" up; in_ "$4" ip addr add "$6" dev "$2"; in_ "$4" ip link set "$2" up; }
wire a1 b1 $A $B 10.77.1.1/24 10.77.1.2/24   # the first network
wire a2 b2 $A $B 10.77.2.1/24 10.77.2.2/24   # the second network
wire a3 r1 $A $R 10.77.3.1/24 10.77.3.2/24   # the way to the relay
wire b3 r2 $B $R 10.77.4.1/24 10.77.4.2/24
P="--home $W/phone --name Phone"; H="--home $W/laptop --port 47400 --numbers yes"
# exec, so that the number belongs to the listener itself and can be stopped.
listen() { (exec nsenter -t "$B" -n "$EXE" listen $H --name Laptop "$@") > "$W/listen.log" 2>&1 & LP=$!; for _ in $(seq 100); do grep -q READY "$W/listen.log" && break; sleep .1; done; ID=$(sed -n 's/^READY \([0-9a-f]*\).*/\1/p' "$W/listen.log"); }
sum() { sed -n 's/.*sha256 //p' "$1" | head -1; }
same() { [ -f "$2" ] && [ "$(sha256sum < "$2" | cut -d' ' -f1)" = "$(sum "$1")" ]; }

listen --dir "$W/in"
AT=10.77.1.2:47400,10.77.2.2:47400
in_ $A "$EXE" pair $P --to $ID --at $AT --numbers yes > "$W/pair.log" 2>&1; say $? "pairing over the first network"
in_ $A ip link set a2 down
in_ $A "$EXE" send gen:600000000:n $P --as Film.mp4 --to $ID --at $AT --slow 60 --patience 120 > "$W/s1.log" 2>&1 & S=$!
sleep 3; in_ $A ip link set a2 up; in_ $A ip link set a1 down; echo "  the first network is gone, the second one is there"
wait $S; R1=$?; same "$W/s1.log" "$W/in/Film.mp4"; say $(( R1 | $? )) "the network changed during a transfer"
sed 's/^/  /' "$W/s1.log"
in_ $A ip link set a1 up
kill $LP; wait $LP 2>/dev/null

mount -t tmpfs -o size=200m tmpfs "$W/small"
listen --dir "$W/small"
in_ $A "$EXE" send gen:500000000:f $P --as Big.bin --to $ID --at $AT > "$W/s2.log" 2>&1; R2=$?
{ [ $R2 != 0 ] && grep -q "not enough space" "$W/s2.log" && [ ! -e "$W/small/Big.bin" ]; }; say $? "a full disk is noticed before anything is sent"
kill $LP; wait $LP 2>/dev/null

if [ -n "$RELAY" ]; then
  in_ $A ip link set a1 down; in_ $A ip link set a2 down
  # Both sides reach the relay under the same address, but never each other.
  in_ $R ip addr add 10.77.9.9/32 dev lo
  (exec nsenter -t "$R" -n "$RELAY" --dev) > "$W/relay.log" 2>&1 & sleep 2
  in_ $A ip route add 10.77.9.9 via 10.77.3.2; in_ $B ip route add 10.77.9.9 via 10.77.4.2
  U=http://10.77.9.9:3340
  listen --dir "$W/in" --relay $U
  in_ $A ping -c1 -W1 10.77.4.1 > /dev/null 2>&1 && echo "  WARNING: a direct way exists"
  in_ $A "$EXE" send gen:50000000:r $P --as "Through the relay.bin" --to $ID --relay $U > "$W/s3.log" 2>&1; R3=$?
  same "$W/s3.log" "$W/in/Through the relay.bin"; say $(( R3 | $? )) "sending only through our own relay"
  sed 's/^/  /' "$W/s3.log"; [ $R3 = 0 ] || { cat "$W/listen.log"; tail -5 "$W/relay.log"; }
fi
umount "$W/small"; rm -rf "$W"
exit $bad
