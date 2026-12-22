//! Owner-only global policies, fenced action ledger, bounded group fanout and bulk confirmation.
use crate::{core::{AppState,database::{Database,collections}},utils::premium_emoji::{escape_html,pe}};
use futures::TryStreamExt;
use mongodb::{bson::{doc,Document,Bson},Collection};
use once_cell::sync::Lazy;
use std::{sync::Arc,time::{Duration,Instant}};
use teloxide::{prelude::*,types::{ChatId,UserId,ChatMemberStatus,ChatMemberKind}};
const MAX_CHATS:usize=1000;
const MAX_USERS:usize=500;
static DELETE_SLOTS:Lazy<Arc<tokio::sync::Semaphore>>=Lazy::new(||Arc::new(tokio::sync::Semaphore::new(8)));
static RUN:Lazy<tokio::sync::Mutex<()>>=Lazy::new(||tokio::sync::Mutex::new(()));
#[derive(Clone,Copy,PartialEq,Debug)]
enum Kind {Ban,Mute}
impl Kind {fn key(self)->&'static str{if self==Self::Ban{"gban"}else{"gmute"}}}
pub const HELP:&str="<b>Global Actions · configured owners</b>\n\n<code>/gmute</code>, <code>/ungmute</code>, <code>/gban</code>, <code>/ungban</code> — reply or provide a positive user ID / resolvable @username\n<code>/gmuted [page]</code>, <code>/gbanned [page]</code> — durable policy lists; /gbannedusers is an alias\n<code>/ungmuteall</code>, <code>/ungbanall</code> — request a scoped confirmation token, then repeat with that token within 120 seconds\n<code>/globalstatus ID</code> — inspect policy and application ledger\n\nGlobal mute deletes new and edited group messages when permissions allow; it does not restrict account permissions. Global ban attempts known served groups and future group messages, recording acknowledged bans. Unban only targets recorded groups; it cannot distinguish a later manual re-ban. No exact all-groups guarantee when permissions, deadlines or network failures prevent completion.\n\nOnly configured bot owners can run these commands (including bulk/dev actions). Owners, sudo users and the bot are protected targets. Fanout is bounded; unknown API outcomes fence further action for operator review. No automatic retries or lease takeover. Requires an isolated Mongo database per bot. New UI is English.";
fn collection(db:&Database,kind:Kind)->Result<Collection<Document>,&'static str>{db.collection(if kind==Kind::Ban{collections::GBAN}else{collections::MGMT_SETTINGS}).ok_or("MongoDB unavailable")}
fn filter(kind:Kind,user:u64)->Document {if kind==Kind::Ban{doc!{"user_id":user as i64}}else{doc!{"chat_id":0,"key":format!("gmute:{user}")}}}
fn active(kind:Kind,record:&Document)->bool {if kind==Kind::Ban{record.get_bool("active").unwrap_or(true)}else{record.get_str("value").map(|v|v=="true"||v=="1").unwrap_or(false)}}
fn revision(record:&Document)->i64 {record.get_i64("revision").unwrap_or(0)}
fn apply_cache(db:&Database,kind:Kind,user:u64,on:bool) {
    if kind==Kind::Ban {if on{db.gbanned_cache.insert(user,());}else{db.gbanned_cache.remove(&user);}}
    else {db.settings_cache.insert((0,format!("gmute:{user}")),on.to_string());}
}
async fn read(db:&Database,kind:Kind,user:u64)->Result<Option<Document>,&'static str> {
    let mut rows:Vec<Document>=collection(db,kind)?.find(filter(kind,user)).limit(2).await.map_err(|_|"Could not read global policy")?.try_collect().await.map_err(|_|"Policy read interrupted")?;
    if rows.len()>1{return Err("Duplicate legacy policy records: operator reconciliation required");}Ok(rows.pop())
}
async fn records(db:&Database,kind:Kind)->Result<Vec<Document>,&'static str> {
    let query=if kind==Kind::Ban {doc!{"$or":[{"active":{"$ne":false}},{"applied_chats.0":{"$exists":true}}]}}
        else {doc!{"chat_id":0,"key":{"$regex":"^gmute:[0-9]+$"},"value":{"$in":["true","1"]}}};
    let rows:Vec<Document>=collection(db,kind)?.find(query).limit((MAX_USERS+1) as i64).await.map_err(|_|"Policy list unavailable")?.try_collect().await.map_err(|_|"Policy list interrupted")?;
    if rows.len()>MAX_USERS{return Err("More than 500 records: use individual actions; bulk/list snapshot refused rather than truncated");}Ok(rows)
}
fn user_id(record:&Document)->Option<u64> {record.get_i64("user_id").ok().filter(|id|*id>0).map(|id|id as u64)
    .or_else(||record.get_str("key").ok()?.strip_prefix("gmute:")?.parse().ok())}
async fn claim(db:&Database,kind:Kind,user:u64,on:bool,expected:Option<i64>,require_active:bool,actor:u64)->Result<(String,Document),&'static str> {
    let col=collection(db,kind)?;
    if read(db,kind,user).await?.is_none(){
        if expected.is_some()||require_active{return Err("Policy changed since snapshot");}
        let mut initial=doc!{"_id":format!("{}:{user}",kind.key()),"user_id":user as i64,"active":false,"revision":0i64,"applied_chats":Bson::Array(vec![])};
        if kind==Kind::Mute {initial.insert("chat_id",0);initial.insert("key",format!("gmute:{user}"));initial.insert("value","false");}
        col.update_one(filter(kind,user),doc!{"$setOnInsert":initial}).upsert(true).await.map_err(|_|"Policy initialization unconfirmed")?;
    }
    let before=read(db,kind,user).await?.ok_or("Policy disappeared")?;
    if expected.is_some_and(|v|revision(&before)!=v)|| (require_active&&!active(kind,&before)){return Err("Policy changed since snapshot");}
    let token=format!("{:032x}",rand::random::<u128>());
    let mut selector=filter(kind,user);selector.insert("op_token",doc!{"$exists":false});
    if before.contains_key("revision"){selector.insert("revision",revision(&before));}else{selector.insert("revision",doc!{"$exists":false});}
    let mut fields=doc!{"active":on,"op_token":&token,"operation":if on{"enable"}else{"disable"},"state":"running","user_id":user as i64,"requested_by":actor as i64,"requested_at_unix":chrono::Utc::now().timestamp()};
    if kind==Kind::Mute {fields.insert("value",on.to_string());}
    let result=col.update_one(selector,doc!{"$set":fields,"$inc":{"revision":1i64}}).await.map_err(|_|"Policy claim unconfirmed; inspect /globalstatus before retrying")?;
    if result.matched_count!=1 {return Err("Policy busy, changed, or fenced for review; inspect /globalstatus");}
    apply_cache(db,kind,user,on);Ok((token,before))
}
async fn ledger(db:&Database,user:u64,token:&str,update:Document)->Result<(),&'static str> {
    let result=collection(db,Kind::Ban)?.update_one(doc!{"user_id":user as i64,"op_token":token},update).await.map_err(|_|"Action ledger acknowledgement lost; further requests stopped")?;
    if result.matched_count!=1{return Err("Action ownership lost; stopped");}Ok(())
}
async fn finish(db:&Database,kind:Kind,user:u64,token:&str)->Result<(),&'static str> {
    let mut selector=filter(kind,user);selector.insert("op_token",token);selector.insert("pending_chat",doc!{"$exists":false});
    let result=collection(db,kind)?.update_one(selector,doc!{"$unset":{"op_token":""},"$set":{"state":"idle"}}).await.map_err(|_|"Completion unconfirmed; inspect /globalstatus")?;
    if result.matched_count!=1{return Err("Action remains fenced for review");}Ok(())
}
async fn served(db:&Database)->Result<Vec<i64>,&'static str> {
    let col=db.collection(collections::CHATS).ok_or("MongoDB unavailable")?;
    let rows:Vec<Document>=col.find(doc!{"chat_id":{"$lt":0}}).limit((MAX_CHATS+1) as i64).await.map_err(|_|"Served groups unavailable")?.try_collect().await.map_err(|_|"Served groups read interrupted")?;
    if rows.len()>MAX_CHATS{return Err("More than 1000 served records; fanout refused rather than silently truncated");}
    let mut chats:Vec<i64>=rows.iter().filter_map(|row|row.get_i64("chat_id").ok().or_else(||row.get_i32("chat_id").ok().map(i64::from))).collect();chats.sort_unstable();chats.dedup();Ok(chats)
}
fn applied(record:&Document)->Vec<i64> {record.get_array("applied_chats").map(|items|items.iter().filter_map(|id|id.as_i64().or_else(||id.as_i32().map(i64::from))).collect()).unwrap_or_default()}
#[derive(Default)]
struct Report {ack:usize,skipped:usize,unconfirmed:usize,left:usize,remaining:usize}
async fn group_action(bot:&Bot,state:&Arc<AppState>,user:u64,chat:i64,on:bool,token:&str)->Result<bool,&'static str> {
    if state.is_owner_or_sudo(user){return Ok(false);}
    let bot_id=state.bot_info.read().map(|info|info.id).unwrap_or(0);if bot_id==0||bot_id==user{return Ok(false);}
    let permission=async {
        let info=bot.get_chat(ChatId(chat)).await.ok()?;
        if !(info.is_group()||info.is_supergroup()){return None;}
        let member=bot.get_chat_member(ChatId(chat),UserId(bot_id)).await.ok()?;
        let permitted=match member.kind {ChatMemberKind::Owner(_)=>true,ChatMemberKind::Administrator(admin)=>admin.can_restrict_members,_=>false};
        if !permitted{return None;}
        let target=bot.get_chat_member(ChatId(chat),UserId(user)).await.ok()?;
        if matches!(target.status(),ChatMemberStatus::Owner|ChatMemberStatus::Administrator){return None;}
        Some(target.status()==ChatMemberStatus::Banned)
    };
    let is_banned=match tokio::time::timeout(Duration::from_secs(5),permission).await {Ok(Some(value))=>value,_=>return Ok(false)};
    if on&&is_banned{return Ok(false);} // Never adopt a pre-existing ban as ours.
    if !on&&!is_banned {ledger(&state.db,user,token,doc!{"$pull":{"applied_chats":chat}}).await?;return Ok(false);}
    ledger(&state.db,user,token,doc!{"$set":{"pending_chat":chat,"pending_action":if on{"ban"}else{"unban"}}}).await?;
    let request=async {if on {bot.ban_chat_member(ChatId(chat),UserId(user)).await.map(|_|())}
        else {bot.unban_chat_member(ChatId(chat),UserId(user)).only_if_banned(true).await.map(|_|())}};
    if !matches!(tokio::time::timeout(Duration::from_secs(5),request).await,Ok(Ok(()))) {
        let _=ledger(&state.db,user,token,doc!{"$set":{"state":"needs_review"}}).await;
        return Err("Telegram result failed/unknown: pending group remains fenced for operator review; not retried");
    }
    let update=if on {doc!{"$addToSet":{"applied_chats":chat},"$unset":{"pending_chat":"","pending_action":""}}}
        else {doc!{"$pull":{"applied_chats":chat},"$unset":{"pending_chat":"","pending_action":""}}};
    ledger(&state.db,user,token,update).await?;Ok(true)
}
async fn change(bot:&Bot,state:&Arc<AppState>,kind:Kind,user:u64,on:bool,expected:Option<i64>,one_chat:Option<i64>,actor:u64)->Result<Report,&'static str> {
    if state.is_owner_or_sudo(user)||user==0||user>i64::MAX as u64||state.bot_info.read().map(|info|info.id==0||info.id==user).unwrap_or(true){return Err("Owners, sudo users, bot and invalid IDs are protected");}
    let candidates=if kind==Kind::Ban&&on {Some(if let Some(chat)=one_chat{vec![chat]}else{served(&state.db).await?})}else{None};
    let (token,before)=claim(&state.db,kind,user,on,expected,one_chat.is_some(),actor).await?;
    let mut report=Report {remaining:applied(&before).len(),..Report::default()};
    if kind==Kind::Ban {
        let chats=candidates.unwrap_or_else(||applied(&before));
        if chats.len()>MAX_CHATS {let _=finish(&state.db,kind,user,&token).await;return Err("Recorded group count exceeds safe fanout limit");}
        let start=Instant::now();
        for (index,chat) in chats.iter().enumerate() {
            if start.elapsed()>Duration::from_secs(45){report.left=chats.len()-index;break;}
            match group_action(bot,state,user,*chat,on,&token).await {
                Ok(true)=>{report.ack+=1; if on {if !applied(&before).contains(chat){report.remaining+=1;}}else{report.remaining=report.remaining.saturating_sub(1);}},Ok(false)=>report.skipped+=1,
                Err(_)=>{report.unconfirmed+=1;report.left=chats.len()-index-1;return Ok(report);}
            }
        }
    }
    finish(&state.db,kind,user,&token).await?;
    if kind==Kind::Ban {report.remaining=applied(&read(&state.db,kind,user).await?.ok_or("Policy disappeared")?).len();}
    Ok(report)
}
async fn notice(state:&Arc<AppState>,msg:&Message,text:&str) {let _=tokio::time::timeout(Duration::from_secs(3),state.tg_rich.send_message(msg.chat.id.0,text,None,Some(msg.id.0),true)).await;}
async fn target(bot:&Bot,msg:&Message,args:&str)->Option<u64> {
    if let Some(reply)=msg.reply_to_message(){if !args.trim().is_empty(){return None;}return reply.from.as_ref().filter(|user|!user.is_bot).map(|user|user.id.0);}
    let arg=args.trim();
    if let Ok(id)=arg.parse::<u64>() {return (id>0&&id<=i64::MAX as u64).then_some(id);}
    let name=arg.strip_prefix('@')?;
    if name.is_empty()||name.len()>32||!name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'){return None;}
    // Bot API cannot resolve arbitrary private usernames; only accept a private user response.
    let lookup=async {
        if let Ok(chat)=bot.get_chat(arg.to_string()).await {
            if chat.is_private() {return Some(chat);}
        }
        let id=crate::core::bot::seen_username(name)?;
        bot.get_chat(ChatId(id as i64)).await.ok()
    };
    let chat=tokio::time::timeout(Duration::from_secs(5),lookup).await.ok()??;
    (chat.is_private()&&chat.id.0>0&&chat.username().is_some_and(|current|current.eq_ignore_ascii_case(name))).then_some(chat.id.0 as u64)
}
struct Confirmation {owner:u64,chat:i64,kind:Kind,token:String,expires:Instant,users:Vec<(u64,i64)>}
static CONFIRM:Lazy<std::sync::Mutex<Option<Confirmation>>>=Lazy::new(||std::sync::Mutex::new(None));
fn report_text(kind:Kind,user:u64,on:bool,r:&Report)->String {
    format!("{} <b>Global action</b>\n\n<blockquote><b>Policy:</b> {} {}\n<b>User:</b> <code>{user}</code>\n<b>Group API acknowledgements:</b> {}\n<b>Skipped/unverified permissions:</b> {}\n<b>Unconfirmed/fenced:</b> {}\n<b>Not visited:</b> {}\n<b>Recorded bans retained:</b> {}</blockquote>\n<i>Counts describe this attempt, not an all-groups guarantee. Muting auto-deletes future messages only where permitted.</i>",pe("SHIELD_CHECK"),kind.key(),if on{"enabled"}else{"disabled"},r.ack,r.skipped,r.unconfirmed,r.left,r.remaining)
}
pub async fn handle(bot:&Bot,msg:&Message,state:&Arc<AppState>,cmd:&str,args:&str)->ResponseResult<bool> {
    if !matches!(cmd,"gmute"|"ungmute"|"gmuted"|"gban"|"ungban"|"gbanned"|"gbannedusers"|"ungmuteall"|"ungbanall"|"globalstatus"|"globalactions"){return Ok(false);}
    let owner=msg.from.as_ref().map(|user|user.id.0).unwrap_or(0);
    if !state.config.is_owner(owner){notice(state,msg,"🚫 Only configured bot owners may run global actions.").await;return Ok(true);}
    if cmd=="globalactions" {notice(state,msg,HELP).await;return Ok(true);}
    let Ok(_guard)=RUN.try_lock() else {notice(state,msg,"A global action is running. Try again after it finishes.").await;return Ok(true);};
    let kind=if cmd.contains("mute"){Kind::Mute}else{Kind::Ban};
    if matches!(cmd,"gmuted"|"gbanned"|"gbannedusers") {
        let page=if args.trim().is_empty(){1}else{args.trim().parse::<usize>().unwrap_or(0)};
        match records(&state.db,kind).await {
            Ok(mut rows)=>{rows.sort_by_key(user_id);let pages=rows.len().div_ceil(30).max(1);
                if page==0||page>pages{notice(state,msg,"Invalid page number.").await;return Ok(true);}
                let items=rows.iter().skip((page-1)*30).take(30).filter_map(|row|Some(format!("• <code>{}</code> · policy {} · recorded groups {}{}",user_id(row)?,if active(kind,row){"on"}else{"off"},applied(row).len(),if row.contains_key("op_token"){" · fenced/running"}else{""}))).collect::<Vec<_>>().join("\n");
                notice(state,msg,&format!("<b>{} records · {page}/{pages}</b>\n{}",kind.key(),if items.is_empty(){"None"}else{&items})).await;},
            Err(error)=>notice(state,msg,error).await,
        }return Ok(true);
    }
    if matches!(cmd,"ungmuteall"|"ungbanall") {
        if args.trim().is_empty(){match records(&state.db,kind).await {
            Ok(rows)=>{let users=rows.iter().filter_map(|row|Some((user_id(row)?,revision(row)))).collect::<Vec<_>>();
                let token=format!("{:032x}",rand::random::<u128>());let count=users.len();
                if let Ok(mut pending)=CONFIRM.lock(){*pending=Some(Confirmation{owner,chat:msg.chat.id.0,kind,token:token.clone(),expires:Instant::now()+Duration::from_secs(120),users});}
                notice(state,msg,&format!("⚠️ Clear this snapshot of {count} {} records? Repeat <code>/{cmd} {token}</code> here within 120 seconds. Changed records are skipped. This replaces any previous confirmation.",kind.key())).await;},
            Err(error)=>notice(state,msg,error).await,
        }return Ok(true);}
        let snapshot=CONFIRM.lock().ok().and_then(|mut slot|{
            let valid=slot.as_ref().is_some_and(|p|p.owner==owner&&p.chat==msg.chat.id.0&&p.kind==kind&&p.token==args.trim()&&p.expires>Instant::now());
            if valid {slot.take()}else{None}
        });
        let Some(snapshot)=snapshot else {notice(state,msg,"Confirmation invalid, expired, already used or from another chat/action.").await;return Ok(true);};
        let (mut done,mut failed)=(0usize,0usize);let start=Instant::now();let total=snapshot.users.len();
        for (user,rev) in snapshot.users {
            if start.elapsed()>Duration::from_secs(50){break;}
            match change(bot,state,kind,user,false,Some(rev),None,owner).await {Ok(r) if r.unconfirmed==0&&r.left==0&&r.remaining==0=>done+=1,_=>failed+=1}
        }
        notice(state,msg,&format!("<b>Bulk {} clear</b>\nCompleted policies: {done}\nFailed/changed/incomplete: {failed}\nNot visited: {}\nGroup-level skipped/permission results still require /globalstatus review. No retry or blind unban.",kind.key(),total-done-failed)).await;return Ok(true);
    }
    let Some(user)=target(bot,msg,args).await else {notice(state,msg,"Reply to a user or provide one positive ID / resolvable private @username. Use IDs when Telegram cannot resolve a username. No reason arguments.").await;return Ok(true);};
    if cmd=="globalstatus" {for kind in [Kind::Mute,Kind::Ban] {match read(&state.db,kind,user).await {
        Ok(Some(row))=>notice(state,msg,&format!("<b>{} · user {user}</b>\nPolicy: {}\nRevision: {}\nRecorded groups: {}\nFenced/running: {}\nPending group: {}\nOperator review is required for stranded/unknown operations; no automatic takeover.",kind.key(),active(kind,&row),revision(&row),applied(&row).len(),row.contains_key("op_token"),row.get_i64("pending_chat").map(|id|id.to_string()).unwrap_or_else(|_|"None".into()))).await,
        Ok(None)=>notice(state,msg,&format!("{}: no record for {user}",kind.key())).await,Err(e)=>notice(state,msg,e).await,
    }}return Ok(true);}
    match change(bot,state,kind,user,matches!(cmd,"gmute"|"gban"),None,None,owner).await {
        Ok(report)=>notice(state,msg,&report_text(kind,user,matches!(cmd,"gmute"|"gban"),&report)).await,
        Err(error)=>notice(state,msg,&escape_html(error)).await,
    }
    Ok(true)
}
/// New and edited group messages; protected targets are never globally acted on.
pub async fn enforce_message(bot:&Bot,msg:&Message,state:&Arc<AppState>)->bool {
    if !(msg.chat.is_group()||msg.chat.is_supergroup()){return false;}
    let Some(user)=msg.from.as_ref() else{return false;};
    if user.is_bot||state.is_owner_or_sudo(user.id.0){return false;}
    let ban=state.db.is_gbanned(user.id.0);let mute=state.db.setting_bool(0,&format!("gmute:{}",user.id.0),false);
    if !ban&&!mute{return false;}
    let Ok(_delete)=Arc::clone(&DELETE_SLOTS).try_acquire_owned() else {return true;};
    let _=tokio::time::timeout(Duration::from_secs(3),async{bot.delete_message(msg.chat.id,msg.id).await}).await;
    if ban {if let Ok(_guard)=RUN.try_lock(){let _=change(bot,state,Kind::Ban,user.id.0,true,None,Some(msg.chat.id.0),0).await;}}
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_bans_and_disabled_policies() {
        assert!(active(Kind::Ban,&doc!{"user_id":42i64}));
        assert!(!active(Kind::Ban,&doc!{"active":false}));
        assert_eq!(revision(&doc!{}),0);
        assert_eq!(revision(&doc!{"revision":7i64}),7);
        assert!(active(Kind::Mute,&doc!{"value":"true"}));
        assert!(!active(Kind::Mute,&doc!{"value":"false"}));
        assert!(!active(Kind::Mute,&doc!{}));
    }
    #[test]
    fn ledger_and_user_keys_are_typed() {
        assert_eq!(applied(&doc!{"applied_chats":[-10i64,-20i32,"not an id"]}),vec![-10,-20]);
        assert_eq!(user_id(&doc!{"key":"gmute:42"}),Some(42));
        assert_eq!(user_id(&doc!{"key":"other:42"}),None);
        assert_ne!(filter(Kind::Ban,42),filter(Kind::Mute,42));
    }
}
