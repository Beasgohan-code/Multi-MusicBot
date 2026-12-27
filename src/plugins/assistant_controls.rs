//! Owner-only, read-only assistant operations. No sessions or account mutations.
use crate::core::AppState;
use once_cell::sync::Lazy;
use std::{sync::{Arc,atomic::Ordering},time::Duration};
use teloxide::{prelude::*,types::{ChatId,UserId,ChatMember,ChatMemberStatus,ChatMemberKind}};

const PAGE_SIZE:usize=8;
static CHECKS:Lazy<Arc<tokio::sync::Semaphore>>=Lazy::new(||Arc::new(tokio::sync::Semaphore::new(2)));
pub const HELP:&str="<b>🎛 Assistant control panel · owners</b>\n\n<b>In private with the bot</b>\n<code>/assistants [page]</code> — configured slots, connection/health and load counters\n<code>/assistant INDEX</code> — one assistant's details and next steps\n\n<b>In a managed group</b>\n<code>/assistantcheck [INDEX]</code> — inspect the active call's assistant, or the existing sticky assignment; an explicit index only selects a diagnostic target\n\n<code>/assistanthelp</code> — this guide\n\n<i>Read-only: no assignment changes, forced health flags, joins, leaves or playback interruption. Fleet information is private-chat-only. Health/counters are local observations, not proof of Telegram authorization, voice readiness or sound. Group checks use fresh Bot API membership observations with bounded timeouts. Session strings are never displayed. English interface.</i>";

fn parse_positive(value:&str)->Option<usize> {
    let value=value.trim();
    if value.is_empty()||!value.bytes().all(|byte|byte.is_ascii_digit()){return None;}
    value.parse::<usize>().ok().filter(|value|*value>0)
}
fn page_bounds(args:&str,total:usize)->Option<(usize,usize,usize)> {
    let page=if args.trim().is_empty(){1}else{parse_positive(args)?};
    let pages=total.div_ceil(PAGE_SIZE).max(1);
    if page>pages{return None;}
    Some((page,pages,(page-1)*PAGE_SIZE))
}
fn health_label(healthy:bool,connected:bool)->&'static str {
    match (healthy,connected) {
        (true,true)=>"🟢 locally healthy / client present",
        (false,true)=>"🟡 unhealthy / client present",
        (_,false)=>"🔴 no connected client",
    }
}
fn next_step(healthy:bool,connected:bool)->&'static str {
    if !connected {"Check deployment MTProto support, configured sessions and startup authorization. Never paste a session into chat."}
    else if !healthy {"Review sanitized deployment logs and account authorization. Do not force the health flag or reassign an active call."}
    else {"Run /assistantcheck in the target group. A healthy client does not prove membership, voice-chat availability or audio delivery."}
}
fn member_label(member:&ChatMember)->&'static str {
    match member.status() {
        ChatMemberStatus::Owner=>"group owner",
        ChatMemberStatus::Administrator=>"administrator",
        ChatMemberStatus::Member=>"member",
        ChatMemberStatus::Restricted=>"restricted (voice permission not established)",
        ChatMemberStatus::Left=>"not a member",
        ChatMemberStatus::Banned=>"banned",
    }
}
fn bot_rights(member:&ChatMember)->String {
    match &member.kind {
        ChatMemberKind::Owner(_)=>"Bot permissions: group owner".into(),
        ChatMemberKind::Administrator(admin)=>format!("Bot permissions: invite users {} · manage video chats {}",if admin.can_invite_users{"yes"}else{"no"},if admin.can_manage_video_chats{"yes"}else{"no"}),
        _=>"Bot is not an admin; membership reads/invite preparation may fail. Grant only the permissions needed.".into(),
    }
}
async fn send(state:&Arc<AppState>,msg:&Message,text:&str) {
    let _=tokio::time::timeout(Duration::from_secs(3),state.tg_rich.send_message(msg.chat.id.0,text,None,Some(msg.id.0),true)).await;
}
async fn membership(bot:&Bot,chat:i64,user:u64)->Option<ChatMember> {
    if user==0||user>i64::MAX as u64{return None;}
    tokio::time::timeout(Duration::from_secs(4),async {bot.get_chat_member(ChatId(chat),UserId(user)).await}).await.ok()?.ok()
}

pub async fn handle(bot:&Bot,msg:&Message,state:&Arc<AppState>,cmd:&str,args:&str)->ResponseResult<bool> {
    if !matches!(cmd,"assistants"|"assistant"|"assistantcheck"|"assistanthelp"){return Ok(false);}
    let actor=msg.from.as_ref().map(|user|user.id.0).unwrap_or(0);
    if actor==0||msg.sender_chat.is_some()||!state.config.is_owner(actor){
        send(state,msg,"🚫 Assistant controls are for configured bot owners only.").await;return Ok(true);
    }
    if cmd=="assistanthelp"||matches!(args.trim(),"help"|"-h"|"--help"){
        send(state,msg,HELP).await;return Ok(true);
    }
    if cmd!="assistantcheck" {
        if !msg.chat.is_private(){send(state,msg,"Open a private chat with me for /assistants or /assistant INDEX. Use /assistantcheck here for this group only.").await;return Ok(true);}
        let total=state.assistants.total_count();
        if cmd=="assistants" {
            let Some((page,pages,start))=page_bounds(args,total) else {send(state,msg,"Invalid page. Use /assistants or /assistants 2.").await;return Ok(true);};
            let mut text=format!("<b>🎛 Assistants · {page}/{pages}</b>\nConfigured: {total} · local healthy flags: {}\n\n",state.assistants.healthy_count());
            if total==0{text.push_str("No assistant slots configured. Configure sessions securely in the deployment environment, not in Telegram.\n");}
            for index in (start+1)..=total.min(start+PAGE_SIZE) {
                if let Some(instance)=state.assistants.get_instance(index){
                    text.push_str(&format!("<b>#{index}</b> {}\nCall counter: {} · sticky groups: {}\n",health_label(instance.healthy.load(Ordering::Relaxed),state.assistants.is_connected(index)),instance.active_calls.load(Ordering::Relaxed),state.assistants.assigned_chat_count(index)));
                }
            }
            text.push_str("\nUse /assistant INDEX for next steps. Counters are approximate, process-local snapshots, not proof of live calls. No state was changed.");
            if page<pages{text.push_str(&format!("\nNext: <code>/assistants {}</code>",page+1));}
            if page>1{text.push_str(&format!("\nPrevious: <code>/assistants {}</code>",page-1));}
            send(state,msg,&text).await;return Ok(true);
        }
        let Some(index)=parse_positive(args) else {send(state,msg,"Use /assistant INDEX, for example /assistant 1. See /assistants for slots.").await;return Ok(true);};
        let Some(instance)=state.assistants.get_instance(index) else {send(state,msg,"That assistant slot is not configured. Use /assistants.").await;return Ok(true);};
        let healthy=instance.healthy.load(Ordering::Relaxed);let connected=state.assistants.is_connected(index);
        let text=format!("<b>🎛 Assistant #{index}</b>\n\n{}\nMTProto compiled: {}\nCall counter: {}\nSticky group assignments: {}\n\n<b>Next step</b>\n{}\n\n<i>Read-only local snapshot. No credentials, dialogs or cross-group identifiers displayed.</i>",health_label(healthy,connected),cfg!(feature="mtproto"),instance.active_calls.load(Ordering::Relaxed),state.assistants.assigned_chat_count(index),next_step(healthy,connected));
        send(state,msg,&text).await;return Ok(true);
    }
    if !(msg.chat.is_group()||msg.chat.is_supergroup()){send(state,msg,"Run /assistantcheck in the group you want to inspect. It never accepts another group's ID.").await;return Ok(true);}
    let active=state.voice.get_call(msg.chat.id.0).map(|call|call.assistant_index);
    let sticky=state.assistants.assigned_index(msg.chat.id.0);
    let (index,source)=if args.trim().is_empty(){
        match active.or(sticky){Some(index)=>(index,if active.is_some(){"active call record"}else{"sticky assignment"}),None=>{send(state,msg,"No active-call or sticky assistant assignment for this group. Nothing was allocated. An owner can inspect a configured slot with /assistantcheck INDEX.").await;return Ok(true);}}
    }else{let Some(index)=parse_positive(args) else {send(state,msg,"Use /assistantcheck or /assistantcheck INDEX (positive slot number only).").await;return Ok(true);};(index,"explicit diagnostic target; assignment unchanged")};
    let Some(instance)=state.assistants.get_instance(index) else {send(state,msg,"That assistant slot is not configured. No assignment was changed.").await;return Ok(true);};
    let healthy=instance.healthy.load(Ordering::Relaxed);let connected=state.assistants.is_connected(index);
    let mut text=format!("<b>🔎 Group assistant check · #{index}</b>\nSelection: {source}\n{}\n",health_label(healthy,connected));
    if let Some(actual)=active {text.push_str(&format!("Active call record uses assistant #{actual}.\n"));}
    if let Some(assigned)=sticky {text.push_str(&format!("Sticky assignment: #{assigned}.\n"));}
    if active.zip(sticky).is_some_and(|(call,assigned)|call!=assigned){text.push_str("⚠️ Call and sticky assignment differ. This check will not reconcile or reassign them.\n");}
    if !healthy||!connected {text.push_str("\nFresh membership checks skipped: the assistant is not locally healthy and connected. Inspect /assistant INDEX privately. No health flags or playback state were changed.");send(state,msg,&text).await;return Ok(true);}
    let Ok(_permit)=Arc::clone(&CHECKS).try_acquire_owned() else {send(state,msg,"Assistant checks are busy. Try again shortly; no work was queued.").await;return Ok(true);};
    let assistant_id=state.assistants.assistant_user_id(index);
    let bot_id=state.bot_info.read().map(|info|info.id).unwrap_or(0);
    let (assistant,bot_member)=tokio::join!(membership(bot,msg.chat.id.0,assistant_id),membership(bot,msg.chat.id.0,bot_id));
    text.push_str(&format!("\n<b>Fresh membership observations</b>\nAssistant: {}\n",assistant.as_ref().map(member_label).unwrap_or("unknown — timeout, unavailable identity or API refusal")));
    if let Some(member)=bot_member {text.push_str(&bot_rights(&member));}else{text.push_str("Bot permissions: unknown — no rights assumed");}
    text.push_str("\n\n<i>This does not test MTProto authorization, an open voice chat, ability to speak or audible playback. No invite links were created, and no account joined, left or changed assignment.</i>");
    send(state,msg,&text).await;Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_reject_overflow_zero_and_extra_arguments() {
        assert_eq!(page_bounds("",0),Some((1,1,0)));
        assert_eq!(page_bounds("2",9),Some((2,2,8)));
        for input in ["0","-1","+1","1 2","184467440737095516160","3"] {assert!(page_bounds(input,9).is_none(),"{input}");}
        assert_eq!(parse_positive(" 2 "),Some(2));
    }
    #[test]
    fn assistant_readiness_does_not_claim_live_voice() {
        assert!(health_label(true,false).contains("no connected client"));
        assert!(next_step(true,true).contains("does not prove"));
        assert!(next_step(false,true).contains("Do not force"));
        assert!(next_step(false,false).contains("Never paste a session"));
        assert!(!HELP.contains("/assistantleave"));
    }
}
