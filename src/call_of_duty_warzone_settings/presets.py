"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Buy Station Radar': 'Buy Station Radar for COD Warzone.',
    'No Recoil': 'COD Warzone entry called No Recoil.',
    'Aimbot a7f': 'COD Warzone entry called Aimbot a7f.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# x383-3aaf
