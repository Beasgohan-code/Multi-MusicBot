from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class StickerTools(unittest.TestCase):
    def test_scoped_bounded_media(self):
        s=(R/'src/plugins/stickers.rs').read_text()
        for value in ['has_protected_content','reply.chat.id != msg.chat.id','try_acquire_owned','BoundedBuffer','spawn_blocking','ImageFormat::Png','max_alloc','timeout']:
            self.assertIn(value,s)
        self.assertNotIn('Command::new',s)
    def test_real_commands_are_routed_and_help_is_honest(self):
        s=(R/'src/plugins/stickers.rs').read_text()
        for cmd in ['"stickerid"','"stickerinfo"','"stinfo"','"getsticker"','"getvideo"']:
            self.assertIn(cmd,s)
        self.assertIn('stickers::handle',(R/'src/core/bot/mod.rs').read_text())
        self.assertIn('Stickers',(R/'src/plugins/tools/mod.rs').read_text())
        self.assertIn('not yet available',s)
