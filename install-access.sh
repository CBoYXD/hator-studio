#!/bin/sh
set -eu
# Use the exact rule below even when installed outside the source tree.
exec pkexec /usr/bin/sh -ec '
rule=/etc/udev/rules.d/70-hator-studio.rules
set -C
if [ ! -e "$rule" ]; then
  umask 022
  echo "SUBSYSTEM==\"hidraw\", ATTRS{idVendor}==\"379a\", ATTRS{idProduct}==\"3904\", ENV{ID_USB_INTERFACE_NUM}==\"01\", TAG+=\"uaccess\"" > "$rule"
fi
udevadm control --reload-rules
udevadm trigger --action=change --subsystem-match=hidraw --property-match=ID_VENDOR_ID=379a --property-match=ID_MODEL_ID=3904 --property-match=ID_USB_INTERFACE_NUM=01 --settle
'
