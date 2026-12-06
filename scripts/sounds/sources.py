"""Where every sound in uQ's packs comes from. All CC0 1.0: checked on each source's own page
(see sounds/CREDITS.md, which render.py writes from this table)."""

KENNEY = "Kenney (kenney.nl)"
OGA = "https://opengameart.org/sites/default/files/"

# key: (archive or file URL, author, page). Zips are unpacked flat into the cache.
ZIPS = {
    "kif": (OGA + "kenney_interfaceSounds.zip", KENNEY + ", Interface Sounds",
            "https://kenney.nl/assets/interface-sounds"),
    "kui": (OGA + "UI_SFX_Set.zip", KENNEY + ", UI Audio", "https://kenney.nl/assets/ui-audio"),
    "rpg": (OGA + "RPGsounds_Kenney.zip", KENNEY + ", RPG Audio",
            "https://opengameart.org/content/50-rpg-sound-effects"),
    "ksf": (OGA + "sci-fi_sounds.zip", KENNEY + ", Sci-fi Sounds",
            "https://opengameart.org/content/sci-fi-sounds"),
    "retro": (OGA + "The%20Essential%20Retro%20Video%20Game%20Sound%20Effects%20Collection%20%5B512%20sounds%5D.zip",
              "Juhani Junkala (SubspaceAudio), 512 Sound Effects (8-bit style)",
              "https://opengameart.org/content/512-sound-effects-8-bit-style"),
    "rd": (OGA + "sci-fi-sfx.zip", "rubberduck, 50 CC0 Sci-Fi SFX",
           "https://opengameart.org/content/50-cc0-sci-fi-sfx"),
    "hael": (OGA + "ui_sounds.zip", "HaelDB, UI Sounds", "https://opengameart.org/content/ui-sounds-0"),
}

# Freesound sound id: (author, title). Played from Freesound's public preview of each.
FREESOUND = {
    174647: ("qubodup", "tapping glass"),
    189318: ("qubodup", "Glass Ding"),
    257349: ("arseniiv", "small water drops"),
    273870: ("beskhu", "water drop 1"),
    318687: ("ramsamba", "Typewriter Bell"),
    334201: ("WasabiWielder", "Paper Crumple 1"),
    398496: ("Anthousai", "wind chimes - single 04"),
    477641: ("Joao_Janz", "Power Cord Unplug 1_2"),
    573805: ("hollandm", "Singing Bowl, long without reverb"),
    579884: ("yfjesse", "Yunon YN500 Camera Shutter"),
    692828: ("hollandm", "Woodblock-soft"),
    854742: ("justamudkip", "Camera Shutter #2"),
    877976: ("Qvantor", "Swish Swipe Short"),
    878238: ("Qvantor", "UI Click Wooden"),
    878245: ("Qvantor", "UI Bubble Pop"),
    878249: ("Qvantor", "UI Modal Open Chime"),
    878253: ("Qvantor", "UI Pop-up Open"),
    878254: ("Qvantor", "UI Toast Notification"),
    878599: ("Qvantor", "Power Up Charge"),
    878606: ("Qvantor", "Task Complete Pop"),
    879272: ("Qvantor", "Low Thud"),
    879790: ("Qvantor", "Message Pop"),
    879794: ("Qvantor", "Attention Alert Double Ding"),
    879798: ("Qvantor", "Wind Chimes"),
    881265: ("Qvantor", "Quick Charge Ready"),
    881737: ("Qvantor", "Glitch UI Blip"),
    881748: ("Qvantor", "Corrupted Error Beep"),
    881753: ("Qvantor", "Glitchy Power Down"),
    881762: ("Qvantor", "CRT TV Turn Off"),
    882926: ("Qvantor", "Digital Watch Alarm"),
    882940: ("Qvantor", "Missile Lock Warning"),
    882941: ("Qvantor", "Warning Beep"),
}


def freesound_page(sid: int) -> str:
    return f"https://freesound.org/s/{sid}/"
