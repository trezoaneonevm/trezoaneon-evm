#!/bin/bash
set -euo pipefail

: ${EVM_LOADER:=$(trezoa address -k evm_loader-keypair.json)}
: ${SOLANA_URL:?is not set}

./wait-for-trezoa.sh "$@"

if [ $# -eq 0 ]; then
  if trezoaneon-cli --url $SOLANA_URL --evm_loader $EVM_LOADER --loglevel off init-environment > /dev/null; then
    echo "Executed trezoaneon-cli init-environment successfully"
    exit 0
  fi
else
  WAIT_TIME=$1
  echo "Waiting $WAIT_TIME seconds for NeonEVM to be available at $SOLANA_URL:$EVM_LOADER"
  for i in $(seq 1 $WAIT_TIME); do
    echo "Try trezoaneon-cli init-environment count=$i"
    if trezoaneon-cli --url $SOLANA_URL --evm_loader $EVM_LOADER --loglevel off init-environment > /dev/null; then
      echo "Executed trezoaneon-cli init-environment successfully after count=$i"
      exit 0
    fi
    sleep 1
  done
fi

echo "unable to connect to NeonEVM at $SOLANA_URL:$EVM_LOADER"
exit 1
