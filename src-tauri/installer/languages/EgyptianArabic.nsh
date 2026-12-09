
!insertmacro LANGFILE "EgyptianArabic" "مصرى" "مصرى" "EgyptianArabic"

!ifdef MUI_WELCOMEPAGE
  ${LangFileString} MUI_TEXT_WELCOME_INFO_TITLE "أهلًا بيك في تثبيت $(^NameDA)"
  ${LangFileString} MUI_TEXT_WELCOME_INFO_TEXT "المثبّت هيساعدك تثبّت $(^NameDA).$\r$\n$\r$\nالأفضل تقفل البرامج التانية قبل ما تبدأ عشان ملفات النظام تتحدّث من غير إعادة تشغيل الكمبيوتر.$\r$\n$\r$\n$_CLICK"
!endif

!ifdef MUI_UNWELCOMEPAGE
  ${LangFileString} MUI_UNTEXT_WELCOME_INFO_TITLE "أهلًا بيك في إزالة $(^NameDA)"
  ${LangFileString} MUI_UNTEXT_WELCOME_INFO_TEXT "المثبّت هيساعدك تشيل $(^NameDA).$\r$\n$\r$\nقبل ما تبدأ اتأكد إن $(^NameDA) مش شغّال.$\r$\n$\r$\n$_CLICK"
!endif

!ifdef MUI_LICENSEPAGE
  ${LangFileString} MUI_TEXT_LICENSE_TITLE "اتفاقية الترخيص"
  ${LangFileString} MUI_TEXT_LICENSE_SUBTITLE "اقرا شروط الرخصة قبل تثبيت $(^NameDA)."
  ${LangFileString} MUI_INNERTEXT_LICENSE_BOTTOM "لو موافق على الشروط دوس أنا موافق. الموافقة لازمة لتثبيت $(^NameDA)."
  ${LangFileString} MUI_INNERTEXT_LICENSE_BOTTOM_CHECKBOX "علّم على الخانة اللي تحت لو موافق. لازم توافق عشان تثبّت $(^NameDA). $_CLICK"
  ${LangFileString} MUI_INNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS "اختار أول اختيار تحت لو موافق. لازم توافق عشان تثبّت $(^NameDA). $_CLICK"
!endif

!ifdef MUI_UNLICENSEPAGE
  ${LangFileString} MUI_UNTEXT_LICENSE_TITLE "اتفاقية الترخيص"
  ${LangFileString} MUI_UNTEXT_LICENSE_SUBTITLE "اقرا شروط الرخصة قبل ما تشيل $(^NameDA)."
  ${LangFileString} MUI_UNINNERTEXT_LICENSE_BOTTOM "لو موافق على الشروط دوس أنا موافق. الموافقة لازمة لإزالة $(^NameDA)."
  ${LangFileString} MUI_UNINNERTEXT_LICENSE_BOTTOM_CHECKBOX "علّم على الخانة اللي تحت لو موافق. لازم توافق عشان تشيل $(^NameDA). $_CLICK"
  ${LangFileString} MUI_UNINNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS "اختار أول اختيار تحت لو موافق. لازم توافق عشان تشيل $(^NameDA). $_CLICK"
!endif

!ifdef MUI_LICENSEPAGE | MUI_UNLICENSEPAGE
  ${LangFileString} MUI_INNERTEXT_LICENSE_TOP "دوس Page Down عشان تشوف باقي الشروط."
!endif

!ifdef MUI_COMPONENTSPAGE
  ${LangFileString} MUI_TEXT_COMPONENTS_TITLE "اختار المكوّنات"
  ${LangFileString} MUI_TEXT_COMPONENTS_SUBTITLE "اختار مكوّنات $(^NameDA) اللي عايز تثبّتها."
!endif

!ifdef MUI_UNCOMPONENTSPAGE
  ${LangFileString} MUI_UNTEXT_COMPONENTS_TITLE "اختار المكوّنات"
  ${LangFileString} MUI_UNTEXT_COMPONENTS_SUBTITLE "اختار مكوّنات $(^NameDA) اللي عايز تشيلها."
!endif

!ifdef MUI_COMPONENTSPAGE | MUI_UNCOMPONENTSPAGE
  ${LangFileString} MUI_INNERTEXT_COMPONENTS_DESCRIPTION_TITLE "الوصف"
  !ifndef NSIS_CONFIG_COMPONENTPAGE_ALTERNATIVE
    ${LangFileString} MUI_INNERTEXT_COMPONENTS_DESCRIPTION_INFO "حطّ المؤشر على المكوّن عشان تشوف وصفه."
  !else
    ${LangFileString} MUI_INNERTEXT_COMPONENTS_DESCRIPTION_INFO "اختار مكوّن عشان تشوف وصفه."
  !endif
!endif

!ifdef MUI_DIRECTORYPAGE
  ${LangFileString} MUI_TEXT_DIRECTORY_TITLE "اختار مكان التثبيت"
  ${LangFileString} MUI_TEXT_DIRECTORY_SUBTITLE "اختار فولدر تثبيت $(^NameDA)."
!endif

!ifdef MUI_UNDIRECTORYPAGE
  ${LangFileString} MUI_UNTEXT_DIRECTORY_TITLE "اختار مكان الإزالة"
  ${LangFileString} MUI_UNTEXT_DIRECTORY_SUBTITLE "اختار الفولدر اللي هتشيل منه $(^NameDA)."
!endif

!ifdef MUI_INSTFILESPAGE
  ${LangFileString} MUI_TEXT_INSTALLING_TITLE "التثبيت شغّال"
  ${LangFileString} MUI_TEXT_INSTALLING_SUBTITLE "استنى لحد ما $(^NameDA) يتثبّت."
  ${LangFileString} MUI_TEXT_FINISH_TITLE "التثبيت خلص"
  ${LangFileString} MUI_TEXT_FINISH_SUBTITLE "التثبيت خلص بنجاح."
  ${LangFileString} MUI_TEXT_ABORT_TITLE "التثبيت وقف"
  ${LangFileString} MUI_TEXT_ABORT_SUBTITLE "التثبيت ما كملش بنجاح."
!endif

!ifdef MUI_UNINSTFILESPAGE
  ${LangFileString} MUI_UNTEXT_UNINSTALLING_TITLE "الإزالة شغّالة"
  ${LangFileString} MUI_UNTEXT_UNINSTALLING_SUBTITLE "استنى لحد ما $(^NameDA) يتشال."
  ${LangFileString} MUI_UNTEXT_FINISH_TITLE "الإزالة خلصت"
  ${LangFileString} MUI_UNTEXT_FINISH_SUBTITLE "الإزالة خلصت بنجاح."
  ${LangFileString} MUI_UNTEXT_ABORT_TITLE "الإزالة وقفت"
  ${LangFileString} MUI_UNTEXT_ABORT_SUBTITLE "الإزالة ما كملتش بنجاح."
!endif

!ifdef MUI_FINISHPAGE
  ${LangFileString} MUI_TEXT_FINISH_INFO_TITLE "إنهاء تثبيت $(^NameDA)"
  ${LangFileString} MUI_TEXT_FINISH_INFO_TEXT "$(^NameDA) اتثبّت على جهازك.$\r$\n$\r$\nدوس إنهاء عشان تقفل المثبّت."
  ${LangFileString} MUI_TEXT_FINISH_INFO_REBOOT "لازم تعيد تشغيل الجهاز عشان تثبيت $(^NameDA) يخلص. تعيد التشغيل دلوقتي؟"
!endif

!ifdef MUI_UNFINISHPAGE
  ${LangFileString} MUI_UNTEXT_FINISH_INFO_TITLE "إنهاء إزالة $(^NameDA)"
  ${LangFileString} MUI_UNTEXT_FINISH_INFO_TEXT "$(^NameDA) اتشال من جهازك.$\r$\n$\r$\nدوس إنهاء عشان تقفل المثبّت."
  ${LangFileString} MUI_UNTEXT_FINISH_INFO_REBOOT "لازم تعيد تشغيل الجهاز عشان إزالة $(^NameDA) تخلص. تعيد التشغيل دلوقتي؟"
!endif

!ifdef MUI_FINISHPAGE | MUI_UNFINISHPAGE
  ${LangFileString} MUI_TEXT_FINISH_REBOOTNOW "أعد التشغيل دلوقتي"
  ${LangFileString} MUI_TEXT_FINISH_REBOOTLATER "هعيد التشغيل بنفسي بعدين"
  ${LangFileString} MUI_TEXT_FINISH_RUN "شغّل $(^NameDA)"
  ${LangFileString} MUI_TEXT_FINISH_SHOWREADME "اعرض README"
  ${LangFileString} MUI_BUTTONTEXT_FINISH "إنهاء"
!endif

!ifdef MUI_STARTMENUPAGE
  ${LangFileString} MUI_TEXT_STARTMENU_TITLE "اختار فولدر قايمة ابدأ"
  ${LangFileString} MUI_TEXT_STARTMENU_SUBTITLE "اختار فولدر في قايمة ابدأ لاختصارات $(^NameDA)."
  ${LangFileString} MUI_INNERTEXT_STARTMENU_TOP "اختار فولدر الاختصارات في قايمة ابدأ. تقدر كمان تكتب اسم لفولدر جديد."
  ${LangFileString} MUI_INNERTEXT_STARTMENU_CHECKBOX "ما تعملش اختصارات"
!endif

!ifdef MUI_UNCONFIRMPAGE
  ${LangFileString} MUI_UNTEXT_CONFIRM_TITLE "شيل $(^NameDA)"
  ${LangFileString} MUI_UNTEXT_CONFIRM_SUBTITLE "شيل $(^NameDA) من جهازك."
!endif

!ifdef MUI_ABORTWARNING
  ${LangFileString} MUI_TEXT_ABORTWARNING "متأكد إنك عايز تخرج من تثبيت $(^Name)؟"
!endif

!ifdef MUI_UNABORTWARNING
  ${LangFileString} MUI_UNTEXT_ABORTWARNING "متأكد إنك عايز تخرج من إزالة $(^Name)؟"
!endif

!ifdef MULTIUSER_INSTALLMODEPAGE
  ${LangFileString} MULTIUSER_TEXT_INSTALLMODE_TITLE "اختار المستخدمين"
  ${LangFileString} MULTIUSER_TEXT_INSTALLMODE_SUBTITLE "اختار المستخدمين اللي عايز تثبّت لهم $(^NameDA)."
  ${LangFileString} MULTIUSER_INNERTEXT_INSTALLMODE_TOP "اختار إذا كنت عايز تثبّت $(^NameDA) لنفسك بس أو لكل مستخدمي الجهاز. $(^ClickNext)"
  ${LangFileString} MULTIUSER_INNERTEXT_INSTALLMODE_ALLUSERS "ثبّت لكل مستخدمي الجهاز"
  ${LangFileString} MULTIUSER_INNERTEXT_INSTALLMODE_CURRENTUSER "ثبّت ليا بس"
!endif

!if 0
  ${LangFileString} LANGDLL_WINDOWTITLE "لغة التثبيت"
  ${LangFileString} LANGDLL_INFO "اختار اللغة."
!endif
