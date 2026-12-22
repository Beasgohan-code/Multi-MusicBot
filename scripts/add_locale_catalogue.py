"""Reproduce 40 starter locales; untranslated messages use runtime English fallback.

Translations are initial drafts needing native-speaker review. No runtime deps.
"""
import json
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
# code | native name | greeting | welcome | add | commands | language | back | close
DATA = '''bn|বাংলা|স্বাগতম|আপনার দল। আপনার সঙ্গীত।|আমাকে যোগ করুন|কমান্ড|ভাষা|ফিরে যান|বন্ধ করুন
 gu|ગુજરાતી|સ્વાગત છે|તમારું જૂથ. તમારું સંગીત.|મને ઉમેરો|આદેશો|ભાષા|પાછા|બંધ કરો
kn|ಕನ್ನಡ|ಸ್ವಾಗತ|ನಿಮ್ಮ ಗುಂಪು. ನಿಮ್ಮ ಸಂಗೀತ.|ನನ್ನನ್ನು ಸೇರಿಸಿ|ಆಜ್ಞೆಗಳು|ಭಾಷೆ|ಹಿಂದೆ|ಮುಚ್ಚಿ
ml|മലയാളം|സ്വാഗതം|നിങ്ങളുടെ ഗ്രൂപ്പ്. നിങ്ങളുടെ സംഗീതം.|എന്നെ ചേർക്കൂ|കമാൻഡുകൾ|ഭാഷ|തിരികെ|അടയ്ക്കുക
mr|मराठी|स्वागत आहे|तुमचा गट. तुमचे संगीत.|मला जोडा|आदेश|भाषा|मागे|बंद करा
or|ଓଡ଼ିଆ|ସ୍ୱାଗତ|ଆପଣଙ୍କ ଗୋଷ୍ଠୀ। ଆପଣଙ୍କ ସଙ୍ଗୀତ।|ମୋତେ ଯୋଡ଼ନ୍ତୁ|ନିର୍ଦ୍ଦେଶ|ଭାଷା|ପଛକୁ|ବନ୍ଦ କରନ୍ତୁ
pa|ਪੰਜਾਬੀ|ਜੀ ਆਇਆਂ ਨੂੰ|ਤੁਹਾਡਾ ਗਰੁੱਪ। ਤੁਹਾਡਾ ਸੰਗੀਤ।|ਮੈਨੂੰ ਜੋੜੋ|ਕਮਾਂਡਾਂ|ਭਾਸ਼ਾ|ਪਿੱਛੇ|ਬੰਦ ਕਰੋ
ta|தமிழ்|வரவேற்கிறோம்|உங்கள் குழு. உங்கள் இசை.|என்னைச் சேர்க்கவும்|கட்டளைகள்|மொழி|பின்செல்|மூடு
te|తెలుగు|స్వాగతం|మీ సమూహం. మీ సంగీతం.|నన్ను జోడించండి|ఆదేశాలు|భాష|వెనుకకు|మూసివేయి
ur|اردو|خوش آمدید|آپ کا گروپ۔ آپ کی موسیقی۔|مجھے شامل کریں|کمانڈز|زبان|واپس|بند کریں
ne|नेपाली|स्वागतम्|तपाईंको समूह। तपाईंको सङ्गीत।|मलाई थप्नुहोस्|आदेशहरू|भाषा|पछाडि|बन्द गर्नुहोस्
si|සිංහල|සාදරයෙන් පිළිගනිමු|ඔබේ සමූහය. ඔබේ සංගීතය.|මාව එක් කරන්න|විධාන|භාෂාව|ආපසු|වසන්න
fa|فارسی|خوش آمدید|گروه شما. موسیقی شما.|مرا اضافه کن|دستورها|زبان|بازگشت|بستن
ps|پښتو|ښه راغلاست|ستاسو ډله. ستاسو موسیقي.|ما ورزیات کړئ|امرونه|ژبه|شاته|تړل
he|עברית|ברוכים הבאים|הקבוצה שלכם. המוזיקה שלכם.|הוסיפו אותי|פקודות|שפה|חזרה|סגירה
id|Bahasa Indonesia|Selamat datang|Grup Anda. Musik Anda.|Tambahkan saya|Perintah|Bahasa|Kembali|Tutup
ms|Bahasa Melayu|Selamat datang|Kumpulan anda. Muzik anda.|Tambah saya|Arahan|Bahasa|Kembali|Tutup
th|ไทย|ยินดีต้อนรับ|กลุ่มของคุณ เพลงของคุณ|เพิ่มฉัน|คำสั่ง|ภาษา|ย้อนกลับ|ปิด
vi|Tiếng Việt|Chào mừng|Nhóm của bạn. Âm nhạc của bạn.|Thêm tôi|Lệnh|Ngôn ngữ|Quay lại|Đóng
zh|中文|欢迎|你的群组，你的音乐。|添加我|命令|语言|返回|关闭
ja|日本語|ようこそ|あなたのグループに、あなたの音楽を。|追加する|コマンド|言語|戻る|閉じる
ko|한국어|환영합니다|우리 그룹, 우리 음악.|추가하기|명령어|언어|뒤로|닫기
es|Español|Bienvenido|Tu grupo. Tu música.|Añádeme|Comandos|Idioma|Volver|Cerrar
fr|Français|Bienvenue|Votre groupe. Votre musique.|Ajoutez-moi|Commandes|Langue|Retour|Fermer
de|Deutsch|Willkommen|Deine Gruppe. Deine Musik.|Hinzufügen|Befehle|Sprache|Zurück|Schließen
it|Italiano|Benvenuto|Il tuo gruppo. La tua musica.|Aggiungimi|Comandi|Lingua|Indietro|Chiudi
pt|Português|Bem-vindo|O seu grupo. A sua música.|Adicione-me|Comandos|Idioma|Voltar|Fechar
ru|Русский|Добро пожаловать|Ваша группа. Ваша музыка.|Добавить меня|Команды|Язык|Назад|Закрыть
uk|Українська|Ласкаво просимо|Ваша група. Ваша музика.|Додати мене|Команди|Мова|Назад|Закрити
pl|Polski|Witaj|Twoja grupa. Twoja muzyka.|Dodaj mnie|Polecenia|Język|Wstecz|Zamknij
nl|Nederlands|Welkom|Jouw groep. Jouw muziek.|Voeg mij toe|Opdrachten|Taal|Terug|Sluiten
sv|Svenska|Välkommen|Din grupp. Din musik.|Lägg till mig|Kommandon|Språk|Tillbaka|Stäng
no|Norsk|Velkommen|Din gruppe. Din musikk.|Legg meg til|Kommandoer|Språk|Tilbake|Lukk
da|Dansk|Velkommen|Din gruppe. Din musik.|Tilføj mig|Kommandoer|Sprog|Tilbage|Luk
fi|Suomi|Tervetuloa|Sinun ryhmäsi. Sinun musiikkisi.|Lisää minut|Komennot|Kieli|Takaisin|Sulje
el|Ελληνικά|Καλώς ήρθατε|Η ομάδα σας. Η μουσική σας.|Προσθέστε με|Εντολές|Γλώσσα|Πίσω|Κλείσιμο
ro|Română|Bine ai venit|Grupul tău. Muzica ta.|Adaugă-mă|Comenzi|Limbă|Înapoi|Închide
hu|Magyar|Üdvözlünk|A te csoportod. A te zenéd.|Hozzáadás|Parancsok|Nyelv|Vissza|Bezárás
cs|Čeština|Vítejte|Vaše skupina. Vaše hudba.|Přidat mě|Příkazy|Jazyk|Zpět|Zavřít
sw|Kiswahili|Karibu|Kikundi chako. Muziki wako.|Niongeze|Amri|Lugha|Rudi|Funga'''
# choose language | changed | already selected | save failure | unavailable
MESSAGES = '''bn|আপনার ভাষা বেছে নিন|ভাষা পরিবর্তন হয়েছে|এই ভাষা ইতিমধ্যে নির্বাচিত|ভাষা সংরক্ষণ করা যায়নি। আবার চেষ্টা করুন।|এই ভাষা উপলব্ধ নয়
 gu|તમારી ભાષા પસંદ કરો|ભાષા બદલાઈ ગઈ|આ ભાષા પહેલેથી પસંદ કરેલી છે|ભાષા સાચવી શકાઈ નથી. ફરી પ્રયાસ કરો.|આ ભાષા ઉપલબ્ધ નથી
kn|ನಿಮ್ಮ ಭಾಷೆಯನ್ನು ಆಯ್ಕೆಮಾಡಿ|ಭಾಷೆ ಬದಲಾಗಿದೆ|ಈ ಭಾಷೆಯನ್ನು ಈಗಾಗಲೇ ಆಯ್ಕೆಮಾಡಲಾಗಿದೆ|ಭಾಷೆ ಉಳಿಸಲಾಗಲಿಲ್ಲ. ಮತ್ತೆ ಪ್ರಯತ್ನಿಸಿ.|ಈ ಭಾಷೆ ಲಭ್ಯವಿಲ್ಲ
ml|നിങ്ങളുടെ ഭാഷ തിരഞ്ഞെടുക്കൂ|ഭാഷ മാറ്റി|ഈ ഭാഷ ഇതിനകം തിരഞ്ഞെടുത്തിട്ടുണ്ട്|ഭാഷ സംരക്ഷിക്കാനായില്ല. വീണ്ടും ശ്രമിക്കൂ.|ഈ ഭാഷ ലഭ്യമല്ല
mr|तुमची भाषा निवडा|भाषा बदलली|ही भाषा आधीच निवडलेली आहे|भाषा जतन करता आली नाही. पुन्हा प्रयत्न करा.|ही भाषा उपलब्ध नाही
or|ଆପଣଙ୍କ ଭାଷା ବାଛନ୍ତୁ|ଭାଷା ବଦଳିଗଲା|ଏହି ଭାଷା ପୂର୍ବରୁ ବଛାଯାଇଛି|ଭାଷା ସଞ୍ଚୟ ହୋଇପାରିଲା ନାହିଁ। ପୁଣି ଚେଷ୍ଟା କରନ୍ତୁ।|ଏହି ଭାଷା ଉପଲବ୍ଧ ନାହିଁ
pa|ਆਪਣੀ ਭਾਸ਼ਾ ਚੁਣੋ|ਭਾਸ਼ਾ ਬਦਲ ਗਈ|ਇਹ ਭਾਸ਼ਾ ਪਹਿਲਾਂ ਹੀ ਚੁਣੀ ਹੋਈ ਹੈ|ਭਾਸ਼ਾ ਸੁਰੱਖਿਅਤ ਨਹੀਂ ਹੋਈ। ਮੁੜ ਕੋਸ਼ਿਸ਼ ਕਰੋ।|ਇਹ ਭਾਸ਼ਾ ਉਪਲਬਧ ਨਹੀਂ
 ta|உங்கள் மொழியைத் தேர்ந்தெடுக்கவும்|மொழி மாற்றப்பட்டது|இந்த மொழி ஏற்கனவே தேர்ந்தெடுக்கப்பட்டது|மொழியைச் சேமிக்க முடியவில்லை. மீண்டும் முயலவும்.|இந்த மொழி கிடைக்கவில்லை
te|మీ భాషను ఎంచుకోండి|భాష మార్చబడింది|ఈ భాష ఇప్పటికే ఎంచుకోబడింది|భాషను సేవ్ చేయలేకపోయాము. మళ్లీ ప్రయత్నించండి.|ఈ భాష అందుబాటులో లేదు
ur|اپنی زبان منتخب کریں|زبان تبدیل ہو گئی|یہ زبان پہلے ہی منتخب ہے|زبان محفوظ نہیں ہو سکی۔ دوبارہ کوشش کریں۔|یہ زبان دستیاب نہیں
ne|आफ्नो भाषा छान्नुहोस्|भाषा परिवर्तन भयो|यो भाषा पहिले नै छानिएको छ|भाषा सुरक्षित गर्न सकिएन। फेरि प्रयास गर्नुहोस्।|यो भाषा उपलब्ध छैन
si|ඔබේ භාෂාව තෝරන්න|භාෂාව වෙනස් කරන ලදී|මෙම භාෂාව දැනටමත් තෝරා ඇත|භාෂාව සුරැකිය නොහැකි විය. නැවත උත්සාහ කරන්න.|මෙම භාෂාව ලබා ගත නොහැක
fa|زبان خود را انتخاب کنید|زبان تغییر کرد|این زبان قبلاً انتخاب شده است|ذخیره زبان ممکن نشد. دوباره تلاش کنید.|این زبان در دسترس نیست
ps|خپله ژبه وټاکئ|ژبه بدله شوه|دا ژبه لا دمخه ټاکل شوې ده|ژبه خوندي نه شوه. بیا هڅه وکړئ.|دا ژبه شتون نه لري
he|בחרו שפה|השפה שונתה|השפה הזו כבר נבחרה|לא ניתן לשמור את השפה. נסו שוב.|השפה הזו אינה זמינה
id|Pilih bahasa Anda|Bahasa diubah|Bahasa ini sudah dipilih|Bahasa tidak dapat disimpan. Coba lagi.|Bahasa ini tidak tersedia
ms|Pilih bahasa anda|Bahasa ditukar|Bahasa ini sudah dipilih|Bahasa tidak dapat disimpan. Cuba lagi.|Bahasa ini tidak tersedia
th|เลือกภาษาของคุณ|เปลี่ยนภาษาแล้ว|เลือกภาษานี้อยู่แล้ว|บันทึกภาษาไม่ได้ โปรดลองอีกครั้ง|ไม่มีภาษานี้
vi|Chọn ngôn ngữ|Đã đổi ngôn ngữ|Ngôn ngữ này đã được chọn|Không thể lưu ngôn ngữ. Hãy thử lại.|Ngôn ngữ này không khả dụng
zh|选择语言|语言已更改|已选择此语言|无法保存语言，请重试。|此语言不可用
ja|言語を選択してください|言語を変更しました|この言語は選択済みです|言語を保存できませんでした。再試行してください。|この言語は利用できません
ko|언어를 선택하세요|언어가 변경되었습니다|이미 선택된 언어입니다|언어를 저장하지 못했습니다. 다시 시도하세요.|이 언어는 사용할 수 없습니다
es|Elige tu idioma|Idioma cambiado|Este idioma ya está seleccionado|No se pudo guardar el idioma. Inténtalo de nuevo.|Este idioma no está disponible
fr|Choisissez votre langue|Langue modifiée|Cette langue est déjà sélectionnée|Impossible d’enregistrer la langue. Réessayez.|Cette langue n’est pas disponible
de|Wähle deine Sprache|Sprache geändert|Diese Sprache ist bereits ausgewählt|Sprache konnte nicht gespeichert werden. Bitte erneut versuchen.|Diese Sprache ist nicht verfügbar
it|Scegli la tua lingua|Lingua cambiata|Questa lingua è già selezionata|Impossibile salvare la lingua. Riprova.|Questa lingua non è disponibile
pt|Escolha o seu idioma|Idioma alterado|Este idioma já está selecionado|Não foi possível guardar o idioma. Tente novamente.|Este idioma não está disponível
ru|Выберите язык|Язык изменён|Этот язык уже выбран|Не удалось сохранить язык. Попробуйте снова.|Этот язык недоступен
uk|Виберіть мову|Мову змінено|Цю мову вже вибрано|Не вдалося зберегти мову. Спробуйте ще раз.|Ця мова недоступна
pl|Wybierz język|Język zmieniony|Ten język jest już wybrany|Nie udało się zapisać języka. Spróbuj ponownie.|Ten język jest niedostępny
nl|Kies je taal|Taal gewijzigd|Deze taal is al geselecteerd|Kan de taal niet opslaan. Probeer opnieuw.|Deze taal is niet beschikbaar
sv|Välj ditt språk|Språket har ändrats|Det här språket är redan valt|Kunde inte spara språket. Försök igen.|Det här språket är inte tillgängligt
no|Velg språk|Språket er endret|Dette språket er allerede valgt|Kunne ikke lagre språket. Prøv igjen.|Dette språket er ikke tilgjengelig
da|Vælg dit sprog|Sproget er ændret|Dette sprog er allerede valgt|Kunne ikke gemme sproget. Prøv igen.|Dette sprog er ikke tilgængeligt
fi|Valitse kieli|Kieli vaihdettu|Tämä kieli on jo valittu|Kieltä ei voitu tallentaa. Yritä uudelleen.|Tämä kieli ei ole saatavilla
el|Επιλέξτε γλώσσα|Η γλώσσα άλλαξε|Αυτή η γλώσσα έχει ήδη επιλεγεί|Δεν ήταν δυνατή η αποθήκευση της γλώσσας. Δοκιμάστε ξανά.|Αυτή η γλώσσα δεν είναι διαθέσιμη
ro|Alege limba|Limba a fost schimbată|Această limbă este deja selectată|Limba nu a putut fi salvată. Încearcă din nou.|Această limbă nu este disponibilă
hu|Válassz nyelvet|A nyelv megváltozott|Ez a nyelv már ki van választva|A nyelvet nem sikerült menteni. Próbáld újra.|Ez a nyelv nem érhető el
cs|Vyberte jazyk|Jazyk byl změněn|Tento jazyk je již vybrán|Jazyk se nepodařilo uložit. Zkuste to znovu.|Tento jazyk není dostupný
sw|Chagua lugha yako|Lugha imebadilishwa|Lugha hii tayari imechaguliwa|Imeshindikana kuhifadhi lugha. Jaribu tena.|Lugha hii haipatikani'''

def generate():
    messages = {parts[0].strip(): parts[1:] for parts in (line.split('|') for line in MESSAGES.splitlines())}
    # Keep the classic resource card explicitly in English, preserving placeholders.
    ping = next(line for line in (ROOT/'strings/langs/en.yml').read_text().splitlines() if line.startswith('ping_status_panel'))
    for line in DATA.splitlines():
        code, name, greeting, welcome, add, commands, language, back, close = line.strip().split('|')
        choose, changed, same, failed, invalid = messages[code]
        values = dict(name=name, welcome_headline='🎵 '+welcome,
                      start_1=f'<b>{greeting} — {{0}}</b>\n\n{welcome}\n\n/help · /play · /settings',
                      S_B_5=add, S_B_8=commands, ST_B_6=language,
                      BACK_BUTTON=back, CLOSE_BUTTON=close, lang_1='🌐 <b>'+choose+'</b>',
                      lang_2='✅ '+changed, lang_same='ℹ️ '+same, lang_save_failed='❌ '+failed,
                      lang_invalid='❌ '+invalid)
        content = '# Starter translation: welcome, navigation and language flow.\n# Other keys use English fallback. Native-speaker review pending.\n'
        content += ''.join(f'{key}: {json.dumps(value, ensure_ascii=False)}\n' for key,value in values.items())
        content += '# Classic resource card currently uses English.\n'+ping+'\n'
        target = ROOT/f'strings/langs/{code}.yml'
        # Never destroy later translation work when recreating starter packs.
        if not target.exists():
            target.write_text(content)

if __name__ == '__main__':
    generate()
