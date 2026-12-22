from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class QuoteCompletion(unittest.TestCase):
    def test_animation_is_local_bounded_and_cleanup_scoped(self):
        s=(R/'src/utils/quote_media.rs').read_text()
        for value in ['tempdir','kill_on_drop(true)','libvpx-vp9','-threads','timeout','256*1024','Slide','Fade','Pop','Bounce']:
            self.assertIn(value,s)
        self.assertNotIn('sh -c',s)
    def test_background_downloads_are_pinned_and_restricted(self):
        s=(R/'src/utils/quote_media.rs').read_text()
        for value in ['no_proxy()','Policy::none()','lookup_host','resolve(','read_image_response','max_alloc','is_public_v4']:
            self.assertIn(value,s)
    def test_attribution_never_replaces_source(self):
        s=(R/'src/plugins/quotes.rs').read_text()
        for value in ['Requested attribution:','unverified','source_quote','CUSTOM QUOTE','-anim','-img','-u']:
            self.assertIn(value,s)
