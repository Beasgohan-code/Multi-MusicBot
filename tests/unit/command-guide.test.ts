import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {commands,searchCommands} from '../../vendor/playeon/playeon-web/src/lib/command-guide.js';
test('guide only lists commands implemented in the actual bot',()=>{
 for(const command of commands){
  const source=readFileSync(`vendor/playeon/playeon-bot/src/commands/${command.source}.ts`,'utf8');
  assert.ok(source.includes(`name: '${command.name}'`),command.name);
  assert.ok(command.description.length>10);assert.ok(command.permission.length>0);
 }
 assert.equal(new Set(commands.map(c=>c.name)).size,commands.length);
});
test('search is bounded, literal, case-insensitive and matches command and description',()=>{
 assert.equal(searchCommands(' /PAUSE ')[0]?.name,'pause');
 assert.ok(searchCommands('upcoming').some(c=>c.name==='queue'));
 assert.deepEqual(searchCommands('['),[]);assert.deepEqual(searchCommands('definitely-no-command'),[]);
 assert.equal(searchCommands('').length,commands.length);
 assert.ok(searchCommands(' '.repeat(10000)).length<=commands.length);
});
