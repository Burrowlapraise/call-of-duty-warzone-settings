#!/bin/sh
set -eu
python -m venv .venv
. .venv/bin/activate
pip install -e .
echo installed call-of-duty-warzone-settings
# ztrz-f7c1
