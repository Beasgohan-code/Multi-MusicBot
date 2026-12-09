import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
test('dashboard exposes real room entry and honest unavailable clone controls, not fabricated metrics',()=>{
 const page=readFileSync('vendor/playeon/playeon-web/src/app/page.tsx','utf8');
 for(const text of ['Your music. Your space.','Clone workspace','Not connected','disabled','/room','Sushi','Playeon','NEXT_PUBLIC_BOT_USERNAME'])assert.ok(page.includes(text),text);
 assert.doesNotMatch(page,/process\.env\.(BOT_TOKEN|API_HASH|MONGO_URI|ROOM_JWT_SECRET)/);
 assert.doesNotMatch(page,/Math\.random|fakeProgress|localStorage/);
});
test('dashboard styles isolate layout and include mobile and reduced-motion support',()=>{
 const css=readFileSync('vendor/playeon/playeon-web/src/app/dashboard.module.css','utf8');
 assert.ok(css.includes('@media'));assert.ok(css.includes('prefers-reduced-motion'));
 assert.ok(css.includes(':focus-visible'));assert.ok(css.includes('minmax(0, 1fr)'));
});
