from pathlib import Path
import unittest
R=Path(__file__).resolve().parents[1]
class UpdateRepository(unittest.TestCase):
    def test_update_uses_configured_repo_without_restart(self):
        s=(R/'src/plugins/sudo/mod.rs').read_text()
        block=s[s.index('async fn do_gitpull('):s.index('// ── Handler',s.index('async fn do_gitpull('))]
        self.assertNotIn('MrZyro/AoiRustTgMusicBot',block)
        self.assertNotIn('std::process::exit',block)
        self.assertIn('github_release_repo(&state.config.github_repo)',block)
        self.assertIn('sudo_release_status',block)
        self.assertIn('StatusCode::NOT_FOUND',block)
        self.assertIn('redirect(reqwest::redirect::Policy::none())',block)
    def test_default_and_validation_cases(self):
        s=(R/'src/config/mod.rs').read_text()
        self.assertIn('https://github.com/Beasgohan-code/Multi-MusicBot',s)
        self.assertIn('fn github_release_repo(',s)
        self.assertIn('github_release_repo_rejects_credentials_and_foreign_hosts',s)

    def test_release_links_are_bounded_and_not_response_supplied(self):
        source=(R/'src/plugins/sudo/mod.rs').read_text()
        block=source[source.index('async fn do_gitpull('):source.index('// ── Handler',source.index('async fn do_gitpull('))]
        self.assertIn('github_release_page(&repo,tag)',block)
        self.assertNotIn('value.get("html_url")',block)
        self.assertNotIn('.expect(',block)
        self.assertIn('github_release_page_keeps_tag_inside_configured_repo',(R/'src/config/mod.rs').read_text())

    def test_rate_limits_do_not_trigger_retries_or_restart(self):
        source=(R/'src/plugins/sudo/mod.rs').read_text()
        self.assertIn('fn release_failure_message(',source)
        self.assertIn('x-ratelimit-remaining',source)
        self.assertIn('StatusCode::TOO_MANY_REQUESTS',source)
        self.assertIn('release_failure_messages_distinguish_rate_limit_from_access',source)
        self.assertNotIn('there is no way to know about an update',(R/'strings/langs/en.yml').read_text())
