import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const config=()=>readFileSync('deploy/render/full-nginx.conf','utf8');
test('gateway applies non-referring and content-sniffing protection even on error responses',()=>{
 const text=config();
 assert.match(text,/add_header Referrer-Policy "no-referrer" always;/);
 assert.match(text,/add_header X-Content-Type-Options "nosniff" always;/);
 assert.match(text,/proxy_hide_header X-Powered-By;/);
 assert.match(text,/proxy_hide_header Referrer-Policy;/);
});
test('authenticated room and media traffic bypasses intermediary caching without disabling range streaming',()=>{
 const text=config();
 assert.match(text,/proxy_cache off;/);assert.match(text,/proxy_store off;/);
 assert.match(text,/location ~ \^\/\(preview\|logo\|video\|media\|avatar\)\(\/\|\$\) \{[\s\S]*?add_header Cache-Control "private, no-store" always;/);
 assert.match(text,/proxy_hide_header Cache-Control;/);
 assert.ok(text.includes('proxy_buffering off;'));assert.ok(text.includes('access_log off;'));
 assert.doesNotMatch(text,/proxy_set_header Range ""|proxy_hide_header Content-Range|proxy_hide_header Accept-Ranges/);
});
test('privacy defaults retain Telegram embedding and WebSocket upgrades',()=>{
 const text=config();
 assert.doesNotMatch(text,/X-Frame-Options|frame-ancestors 'none'/);
 assert.match(text,/proxy_set_header Upgrade \$http_upgrade;/);
 assert.match(text,/location = \/room \{[\s\S]*?proxy_pass \$room_backend;/);
});
test('sensitive locations repeat privacy headers to avoid Nginx add_header inheritance loss',()=>{
 const text=config();
 for(const location of ['location = /room {','location ~ ^/(preview|logo|video|media|avatar)(/|$) {']){
  const start=text.indexOf(location);assert.ok(start>=0);
  const block=text.slice(start,text.indexOf('}',start));
  for(const header of ['Referrer-Policy "no-referrer" always','X-Content-Type-Options "nosniff" always','Cache-Control "private, no-store" always'])assert.ok(block.includes(header),`${location}: ${header}`);
 }
});
