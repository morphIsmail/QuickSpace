
!insertmacro LANGFILE "NigerianPidgin" "Naijá" "Naijá" "NigerianPidgin"

!ifdef MUI_WELCOMEPAGE
  ${LangFileString} MUI_TEXT_WELCOME_INFO_TITLE "Welcome to $(^NameDA) setup"
  ${LangFileString} MUI_TEXT_WELCOME_INFO_TEXT "Dis setup go help you install $(^NameDA).$\r$\n$\r$\nClose other apps before you start so Setup fit update system files without restarting your computer.$\r$\n$\r$\n$_CLICK"
!endif

!ifdef MUI_UNWELCOMEPAGE
  ${LangFileString} MUI_UNTEXT_WELCOME_INFO_TITLE "Welcome to $(^NameDA) removal"
  ${LangFileString} MUI_UNTEXT_WELCOME_INFO_TEXT "Dis setup go help you remove $(^NameDA).$\r$\n$\r$\nMake sure say $(^NameDA) no dey run before you start.$\r$\n$\r$\n$_CLICK"
!endif

!ifdef MUI_LICENSEPAGE
  ${LangFileString} MUI_TEXT_LICENSE_TITLE "Licence agreement"
  ${LangFileString} MUI_TEXT_LICENSE_SUBTITLE "Read di licence terms before you install $(^NameDA)."
  ${LangFileString} MUI_INNERTEXT_LICENSE_BOTTOM "Click I agree if you accept di terms. You need to agree to install $(^NameDA)."
  ${LangFileString} MUI_INNERTEXT_LICENSE_BOTTOM_CHECKBOX "Tick di box below if you agree. You need to agree to install $(^NameDA). $_CLICK"
  ${LangFileString} MUI_INNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS "Choose di first option below if you agree. You need to agree to install $(^NameDA). $_CLICK"
!endif

!ifdef MUI_UNLICENSEPAGE
  ${LangFileString} MUI_UNTEXT_LICENSE_TITLE "Licence agreement"
  ${LangFileString} MUI_UNTEXT_LICENSE_SUBTITLE "Read di licence terms before you remove $(^NameDA)."
  ${LangFileString} MUI_UNINNERTEXT_LICENSE_BOTTOM "Click I agree if you accept di terms. You need to agree to remove $(^NameDA)."
  ${LangFileString} MUI_UNINNERTEXT_LICENSE_BOTTOM_CHECKBOX "Tick di box below if you agree. You need to agree to remove $(^NameDA). $_CLICK"
  ${LangFileString} MUI_UNINNERTEXT_LICENSE_BOTTOM_RADIOBUTTONS "Choose di first option below if you agree. You need to agree to remove $(^NameDA). $_CLICK"
!endif

!ifdef MUI_LICENSEPAGE | MUI_UNLICENSEPAGE
  ${LangFileString} MUI_INNERTEXT_LICENSE_TOP "Press Page Down to see di rest of di terms."
!endif

!ifdef MUI_COMPONENTSPAGE
  ${LangFileString} MUI_TEXT_COMPONENTS_TITLE "Choose parts"
  ${LangFileString} MUI_TEXT_COMPONENTS_SUBTITLE "Choose di parts of $(^NameDA) wey you wan install."
!endif

!ifdef MUI_UNCOMPONENTSPAGE
  ${LangFileString} MUI_UNTEXT_COMPONENTS_TITLE "Choose parts"
  ${LangFileString} MUI_UNTEXT_COMPONENTS_SUBTITLE "Choose di parts of $(^NameDA) wey you wan remove."
!endif

!ifdef MUI_COMPONENTSPAGE | MUI_UNCOMPONENTSPAGE
  ${LangFileString} MUI_INNERTEXT_COMPONENTS_DESCRIPTION_TITLE "Description"
  !ifndef NSIS_CONFIG_COMPONENTPAGE_ALTERNATIVE
    ${LangFileString} MUI_INNERTEXT_COMPONENTS_DESCRIPTION_INFO "Put di pointer on top one part to see wetin e do."
  !else
    ${LangFileString} MUI_INNERTEXT_COMPONENTS_DESCRIPTION_INFO "Choose one part to see wetin e do."
  !endif
!endif

!ifdef MUI_DIRECTORYPAGE
  ${LangFileString} MUI_TEXT_DIRECTORY_TITLE "Choose install folder"
  ${LangFileString} MUI_TEXT_DIRECTORY_SUBTITLE "Choose folder for $(^NameDA)."
!endif

!ifdef MUI_UNDIRECTORYPAGE
  ${LangFileString} MUI_UNTEXT_DIRECTORY_TITLE "Choose removal folder"
  ${LangFileString} MUI_UNTEXT_DIRECTORY_SUBTITLE "Choose di folder wey you wan remove $(^NameDA) from."
!endif

!ifdef MUI_INSTFILESPAGE
  ${LangFileString} MUI_TEXT_INSTALLING_TITLE "E dey install"
  ${LangFileString} MUI_TEXT_INSTALLING_SUBTITLE "Wait as $(^NameDA) dey install."
  ${LangFileString} MUI_TEXT_FINISH_TITLE "Installation don finish"
  ${LangFileString} MUI_TEXT_FINISH_SUBTITLE "Installation finish well."
  ${LangFileString} MUI_TEXT_ABORT_TITLE "Installation don stop"
  ${LangFileString} MUI_TEXT_ABORT_SUBTITLE "Installation no finish well."
!endif

!ifdef MUI_UNINSTFILESPAGE
  ${LangFileString} MUI_UNTEXT_UNINSTALLING_TITLE "E dey remove"
  ${LangFileString} MUI_UNTEXT_UNINSTALLING_SUBTITLE "Wait as $(^NameDA) dey comot."
  ${LangFileString} MUI_UNTEXT_FINISH_TITLE "Removal don finish"
  ${LangFileString} MUI_UNTEXT_FINISH_SUBTITLE "Removal finish well."
  ${LangFileString} MUI_UNTEXT_ABORT_TITLE "Removal don stop"
  ${LangFileString} MUI_UNTEXT_ABORT_SUBTITLE "Removal no finish well."
!endif

!ifdef MUI_FINISHPAGE
  ${LangFileString} MUI_TEXT_FINISH_INFO_TITLE "Finish $(^NameDA) setup"
  ${LangFileString} MUI_TEXT_FINISH_INFO_TEXT "$(^NameDA) don install for your computer.$\r$\n$\r$\nClick Finish to close Setup."
  ${LangFileString} MUI_TEXT_FINISH_INFO_REBOOT "Your computer need restart to finish installing $(^NameDA). You wan restart now?"
!endif

!ifdef MUI_UNFINISHPAGE
  ${LangFileString} MUI_UNTEXT_FINISH_INFO_TITLE "Finish removing $(^NameDA)"
  ${LangFileString} MUI_UNTEXT_FINISH_INFO_TEXT "$(^NameDA) don comot from your computer.$\r$\n$\r$\nClick Finish to close Setup."
  ${LangFileString} MUI_UNTEXT_FINISH_INFO_REBOOT "Your computer need restart to finish removing $(^NameDA). You wan restart now?"
!endif

!ifdef MUI_FINISHPAGE | MUI_UNFINISHPAGE
  ${LangFileString} MUI_TEXT_FINISH_REBOOTNOW "Restart now"
  ${LangFileString} MUI_TEXT_FINISH_REBOOTLATER "I go restart later"
  ${LangFileString} MUI_TEXT_FINISH_RUN "Run $(^NameDA)"
  ${LangFileString} MUI_TEXT_FINISH_SHOWREADME "Show README"
  ${LangFileString} MUI_BUTTONTEXT_FINISH "Finish"
!endif

!ifdef MUI_STARTMENUPAGE
  ${LangFileString} MUI_TEXT_STARTMENU_TITLE "Choose Start menu folder"
  ${LangFileString} MUI_TEXT_STARTMENU_SUBTITLE "Choose Start menu folder for $(^NameDA) shortcuts."
  ${LangFileString} MUI_INNERTEXT_STARTMENU_TOP "Choose where di shortcuts go dey for Start menu. You fit type name to make another folder."
  ${LangFileString} MUI_INNERTEXT_STARTMENU_CHECKBOX "No create shortcuts"
!endif

!ifdef MUI_UNCONFIRMPAGE
  ${LangFileString} MUI_UNTEXT_CONFIRM_TITLE "Remove $(^NameDA)"
  ${LangFileString} MUI_UNTEXT_CONFIRM_SUBTITLE "Remove $(^NameDA) from your computer."
!endif

!ifdef MUI_ABORTWARNING
  ${LangFileString} MUI_TEXT_ABORTWARNING "You sure say you wan quit $(^Name) setup?"
!endif

!ifdef MUI_UNABORTWARNING
  ${LangFileString} MUI_UNTEXT_ABORTWARNING "You sure say you wan quit $(^Name) removal?"
!endif

!ifdef MULTIUSER_INSTALLMODEPAGE
  ${LangFileString} MULTIUSER_TEXT_INSTALLMODE_TITLE "Choose users"
  ${LangFileString} MULTIUSER_TEXT_INSTALLMODE_SUBTITLE "Choose di users wey go get $(^NameDA)."
  ${LangFileString} MULTIUSER_INNERTEXT_INSTALLMODE_TOP "Choose whether to install $(^NameDA) for only you or for everybody wey dey use dis computer. $(^ClickNext)"
  ${LangFileString} MULTIUSER_INNERTEXT_INSTALLMODE_ALLUSERS "Install for everybody wey dey use dis computer"
  ${LangFileString} MULTIUSER_INNERTEXT_INSTALLMODE_CURRENTUSER "Install for only me"
!endif

!if 0
  ${LangFileString} LANGDLL_WINDOWTITLE "Installation language"
  ${LangFileString} LANGDLL_INFO "Choose your language."
!endif
