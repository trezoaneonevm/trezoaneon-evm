#!/bin/bash
set -euo pipefail
set +v

echo "Deploy test..."

export EVM_LOADER=$(trezoa address -k evm_loader-keypair.json)
echo EVM_LOADER=${EVM_LOADER}

echo "Wait for NeonEVM"
wait-for-trezoaneon.sh 240

ELF_PARAMS=$(trezoaneon-cli --evm_loader "$EVM_LOADER" trezoaneon-elf-params evm_loader.so)
echo ${ELF_PARAMS}
export $(python3 -c "
import sys, json
for key, value in json.loads(sys.argv[1])['value'].items():
   print(f'{key}={value}')
" "$ELF_PARAMS")


py.test -n 6 tests/

echo "Deploy test success"
exit 0
