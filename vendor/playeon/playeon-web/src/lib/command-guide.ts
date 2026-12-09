/** Presentation catalogue, not command dispatch or permission authority. */
export const commands = [
 {name:'start',usage:'/start',description:'Open the bot introduction and getting-started options.',permission:'Use in your bot’s private chat.',source:'general/start'},
 {name:'room',usage:'/room',description:'Open your group’s shared listening room through Telegram.',permission:'Room access is checked by the bot.',source:'playback/room'},
 {name:'play',usage:'/play <song name or link>',description:'Request authorized media for the shared room.',permission:'Source availability and room policy apply.',source:'playback/play'},
 {name:'playing',usage:'/playing',description:'See the current track and its room controls.',permission:'Use in the relevant group or room context.',source:'playback/playing'},
 {name:'queue',usage:'/queue',description:'See upcoming tracks without changing playback.',permission:'Use in the relevant group or room context.',source:'playback/queue'},
 {name:'pause',usage:'/pause',description:'Pause the current room track.',permission:'Playback authorization is checked by the bot.',source:'playback/pause'},
 {name:'resume',usage:'/resume',description:'Resume the paused room track.',permission:'Playback authorization is checked by the bot.',source:'playback/resume'},
 {name:'skip',usage:'/skip',description:'Request skipping the current room track.',permission:'Playback authorization and room policy apply.',source:'playback/skip'},
 {name:'end',usage:'/end',description:'End the room playback session.',permission:'Playback authorization is checked by the bot.',source:'playback/end'},
 {name:'2d',usage:'/2d',description:'Choose the lightweight room interface.',permission:'Use the bot-generated room link.',source:'playback/mode2d'},
 {name:'3d',usage:'/3d',description:'Choose the immersive lounge interface.',permission:'Use the bot-generated room link; device support varies.',source:'playback/mode3d'},
] as const;
export function searchCommands(query:string){
 const needle=query.slice(0,160).trim().replace(/^\//,'').toLowerCase();
 return commands.filter(command=>`${command.name} ${command.description}`.toLowerCase().includes(needle));
}
