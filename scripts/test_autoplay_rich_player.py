"""Automatic-track UI wiring contracts, not native/Telegram integration."""
from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class AutoplayRichPlayer(unittest.TestCase):
    def test_successful_auto_advance_uses_shared_rich_panel(self):
        voice=(R/'src/core/voice/mod.rs').read_text()
        advance=voice[voice.index('match self.change_stream(chat_id, next_track.clone()).await'):voice.index('self.advancing.remove(&chat_id);',voice.index('match self.change_stream(chat_id, next_track.clone()).await'))]
        self.assertIn('publish_advanced_player(chat_id, &next_track)',advance)
        self.assertNotIn('.send_message(',advance)
        self.assertNotIn('format_now_playing_card_labels',voice)
        self.assertIn('.spawn_now_playing(',voice)
        self.assertIn('voice.attach_player_ui(panels.clone(), tg_rich.clone())',(R/'src/main.rs').read_text())
    def test_plain_legacy_keyboard_is_not_a_second_player_path(self):
        source=(R/'src/plugins/play/mod.rs').read_text()
        self.assertNotIn('pub fn playback_controls_markup(',source)
        voice=(R/'src/core/voice/mod.rs').read_text()
        self.assertIn('queue.current(chat_id)',voice)
        self.assertIn('current.id!=track.id',voice)
        self.assertIn('Advanced-track player delivery failed; no automatic resend',voice)
