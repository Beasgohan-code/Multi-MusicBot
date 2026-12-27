"""Offline contracts; native and live Telegram validation remain separate."""
from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class SongActivityLayout(unittest.TestCase):
    def test_grouped_layout(self):
        s=(R/'src/utils/activity_logger.rs').read_text()
        for value in ['struct SongDetails','fn song_queue_card','Chat info','Requested by','Track details','Direct stream requested','Pending playback','• Username:']:
            self.assertIn(value,s)
        self.assertNotIn('Queue index',s)
    def test_all_queue_producers_supply_details(self):
        s=(R/'src/plugins/play/mod.rs').read_text()
        self.assertEqual(s.count('ActivityEvent::QueueAccepted'),3)
        self.assertEqual(s.count('details: crate::utils::activity_logger::SongDetails::capture'),3)
        self.assertIn('meta.platform',s)
    def test_no_raw_query_or_source_in_payload(self):
        s=(R/'src/utils/activity_logger.rs').read_text()
        payload=s[s.index('pub struct SongDetails'):s.index('fn safe_label')]
        self.assertNotIn('pub query:',payload)
        self.assertNotIn('pub stream_url:',payload)
        self.assertIn('chat.id.0==chat_id',payload)
        self.assertIn('user.id.0==track.requested_by_id',payload)
