from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class MessageAcknowledgement(unittest.TestCase):
    def test_message_send_requires_checked_positive_id(self):
        source=(R/'src/utils/rich_msg.rs').read_text()
        block=source[source.index('    pub async fn send_message('):source.index('    pub async fn send_message(')+1800]
        self.assertIn('acknowledged_message_id(&res)?',block)
        self.assertNotIn('.unwrap_or(0) as i32',block)

    def test_api_error_description_not_propagated(self):
        source=(R/'src/utils/rich_msg.rs').read_text()
        block=source[source.index('    async fn post_json('):source.index('    pub async fn send_rich_card(')]
        self.assertNotIn('.get("description")',block)
        self.assertIn('error_code',block)
