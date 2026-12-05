:entry_point
@rem Required by batchlib
@goto main


rem ############################################################################
rem Documentation
rem ############################################################################

:doc.help
rem Optional
rem A good documentation to help users how to use this script
echo usage:
echo    %~nx0 [-h^|--help]
echo=
echo    -h^|--help
echo        Show this help message
exit /b 0

rem ############################################################################
rem Metadata
rem ############################################################################

:metadata [return_prefix]
rem Required by updater
set "%~1name=mcsm"
set "%~1version=0.1"
set "%~1authors="
set "%~1license="
set "%~1description=Minecraft Server Manager"
set "%~1release_date=07/25/2025"   :: mm/dd/YYYY
set "%~1url="
set "%~1download_url="
exit /b 0

rem ############################################################################
rem Configurations
rem ############################################################################

:config
rem Optional
call :config.default
call :config.preference
exit /b 0


:config.default
rem Default/common configurations
set "java.min_memory=1024" MB
set "java.max_memory=1024" MB
set "world_dir=worlds/"
set "tmp_dir=!tmp!\!SOFTWARE.name!"
exit /b 0


:config.preference
rem Configurations to change/override
exit /b 0

rem ############################################################################
rem Main
rem ############################################################################

:main
@setlocal EnableDelayedExpansion EnableExtensions
@echo off
if ^"%1^" == "-h" goto doc.help
if ^"%1^" == "--help" goto doc.help
call :metadata SOFTWARE.
call :config
call :load_config
call :main_menu
set "exit_code=!errorlevel!"
@exit /b !exit_code!


:load_config
set "Server.types=vanilla"
set "Server_vanilla.name=Vanilla"
set "Server_vanilla.patterns=server.jar"

set "selected_server=!Server_vanilla.patterns!"

call :ini_parse get selected_world "server.properties" "" "level-name"
call :ini_parse get server_motd "server.properties" "" "motd"
exit /b 0


:main_menu
set "user_input="
cls
echo !SOFTWARE.description! !SOFTWARE.version!
echo=
echo Name   : !server_motd!
echo Server : !selected_server!
echo World  : !selected_world!
echo=
echo 1. Start server
echo 2. Select server
echo 3. Select world
echo 4. Edit server name
echo 5. Initialize settings
echo=
echo 0. Exit
echo=
echo What do you want to do?
set /p "user_input="
echo=
if "!user_input!" == "0" exit /b 0
if "!user_input!" == "1" call :start_server
if "!user_input!" == "2" call :select_server
if "!user_input!" == "3" call :select_world
if "!user_input!" == "4" call :edit_motd
if "!user_input!" == "5" call :initialize_settings
goto main_menu


:start_server
setlocal EnableDelayedExpansion
cls
echo Name   : !server_motd!
echo Server : !selected_server!
echo World  : !selected_world!
echo=
if exist "!selected_server!" (
    java -Xms!java.min_memory!M -Xmx!java.max_memory!M -jar "!selected_server!" nogui
) else (
    1>&2 echo Server not found
)
echo=
pause
exit /b 0


:select_server
cls
set "server_file="
for %%t in (!Server.types!) do (
    for %%f in (!Server_%%t.patterns!) do (
        echo %%~nxf ^(!Server_%%t.name!^)
    )
)
echo=
set "selected_server="
call :input_path selected_server --file --exist --optional ^
    ^ --message "Input server filename (Enter nothing to cancel): " ^
    ^ || exit /b 2
exit /b 0


:select_world
rem !appdata!\PrismLauncher\instances\1.21.5\minecraft\saves
cls
if not exist "!world_dir!" (
    mkdir "!world_dir!"
)
for /d %%f in ("!world_dir!*") do (
    echo %%~nxf
)
echo=
set "user_input="
call :input_path user_input --directory --optional --base-dir "!world_dir!" ^
    ^ --message "Input world name (Enter nothing to cancel): " ^
    ^ || exit /b 2
echo=
for %%f in ("!user_input!") do (
    set "user_input=!world_dir!%%~nxf"
)
call :ini_parse set user_input "server.properties" "" "level-name"
call :ini_parse get selected_world "server.properties" "" "level-name"
if not "!user_input!" == "!selected_world!" (
    1>&2 echo Edit failed
    pause
)
exit /b 0


:edit_motd
set "user_input="
cls
echo Old name   : !server_motd!
echo=
echo Enter new name (Enter nothing to cancel):
set /p "user_input="
echo=
if not defined user_input exit /b 0
call :ini_parse set user_input "server.properties" "" "motd"
call :ini_parse get server_motd "server.properties" "" "motd"
if not "!user_input!" == "!server_motd!" (
    1>&2 echo Edit failed
    pause
)
exit /b 0


:initialize_settings
cls
call :ini_set_if_not "eula.txt" "" "eula" "true"
call :ini_set_if_not "server.properties" "" "online-mode" "false"
echo Done
pause
exit /b 0


rem ############################################################################
rem Library
rem ############################################################################

:lib.dependencies  [return_prefix]
set "%~1install_requires=ini_parse input_path"
exit /b 0


:ini_set_if_not <config_file> <section> <key> <value>
setlocal EnableDelayedExpansion
set "config_file=%~1"
set "section=%~2"
set "key=%~3"
set "expected=%~4"
set "result="
call :ini_parse get result "!config_file!" "!section!" "!key!" || exit /b 2
if not "!result!" == "!expected!" (
    call :ini_parse set expected "!config_file!" "!section!" "!key!" || exit /b 2
)
exit /b 0


rem ############################################################################
rem Tests
rem ############################################################################

:tests.setup
rem Required by unittest/quicktest
rem Called before running any tests here
rem A fail/error/skip here will abort unittest for this file
exit /b 0


:tests.teardown
rem Called after unittest for this file is done. Useful for cleanups.
exit /b 0


:tests.test_something
rem Do some tests here...
rem And if something goes wrong:
:: call %unittest% fail "Something failed"
:: call %unittest% error "The unexpected happened"
:: call %unittest% skip "No internet detected..."
exit /b 0

rem ############################################################################
rem End of File
rem ############################################################################

:EOF
@rem Required by batchlib
@rem DO NOT WRITE ANYTHING YOU NEED TO KEEP BELOW THIS FUNCTION.
@rem ANYTHING BEYOND THIS FUNCTION WILL BE REMOVED WHEN ADDING DEPENDENCIES.
@exit /b


:: Automatically Added by batchlib 3.2b on Sun 07/27/2025 14:42:45.54

:ini_parse <action> <var> <config_file> [section] [key]
if not defined ._shared.strip (
    call :macroify ._shared.strip "%~f0" "strip" || (
        set "._shared.strip=call :strip $args"
    )
)
if not defined ._shared.TAB (
    for /f "delims= " %%t in ('robocopy /l . . /njh /njs') do set "._shared.TAB=%%t"
)
if not defined ._shared.LF (
    set ._shared.LF=^
%=REQUIRED=%
%=REQUIRED=%
)
setlocal EnableDelayedExpansion
set "_action=%~1"
set "_return_var=%~2"
set "_input_file=%~f3"
set "_target_section=%~4"
set "_target_key=%~5"
cd /d "!tmp_dir!" 2> nul || cd /d "!tmp!"
if "!_action!" == "sections" (
    set "_include=section"
) else if "!_action!" == "keys" (
    set "_include=section key"
) else if "!_action!" == "get" (
    set "_include=section matching_key"
) else if "!_action!" == "set" (
    set "_include=section key"
    set "_value_var=!_return_var!"
    set "_write=true"
) else if "!_action!" == "pop" (
    set "_include=section matching_key"
    set "_write=true"
) else (
    1>&2 echo%0: Invalid action '!_action!'
    exit /b 2
)
if not defined _return_var (
    if not "!_action!" == "pop" (
        1>&2 echo%0: Return / value variable is missing & exit /b 2
    )
)
if not exist "!_input_file!" (
    1>&2 echo%0: File not found: "!_input_file!" & exit /b 2
)

set "TAB=!._shared.TAB!"
set "strip=!._shared.strip!"
set "LF=!._shared.LF!"
call :ini_parse._filter_file !_include! || (
    1>&2 echo%0: Fail to save parsing preparation to file & exit /b 3
)
call :ini_parse._parse > ".ini_parse._data" || (
    1>&2 echo%0: Fail to save parse data to file & exit /b 3
)
if not defined _write (
    call :ini_parse._return_value
    exit /b
)
call :ini_parse._edit_file > ".ini_parse._result" || (
    1>&2 echo%0: Fail to save result to file & exit /b 3
)
move /y ".ini_parse._result" "!_input_file!" > nul || exit /b 5
if "!_action!" == "pop" (
    call :ini_parse._return_value
)
exit /b 0
#+++

:ini_parse._filter_file [components] ...
setlocal EnableDelayedExpansion
set _include=%*
set "_components=comment section key matching_key"
for %%v in (!_components!) do (
    set "_include_%%v="
)
for %%v in (!_include!) do (
    set "_include_%%v=true"
)
set "_search="
if defined _include_comment (
    set _search=!_search! /c:"^^[!TAB! ]*[#;]"
)
if defined _include_section (
    set _search=!_search! /c:"^^[!TAB! ]*\[.*\][!TAB! ]*$"
)
if defined _include_key (
    set _search=!_search! /c:"^^[!TAB! ]*[^^#;\[]]*.*="
)
if defined _include_matching_key (
    set "_escaped_key=!_target_key!"
    for %%c in (\ . $ ^^ [ ]) do (
        set "_escaped_key=!_escaped_key:%%c=\%%c!"
    )
    set _search=!_search! /c:"^^[!TAB! ]*!_escaped_key![!TAB! ]*="
)
findstr /n /r !_search! "!_input_file!" > ".ini_parse._tokens"
exit /b 0
#+++

:ini_parse._parse
setlocal EnableDelayedExpansion
if "!_target_section!" == "" (
    set "_match_section=true"
) else set "_match_section="
set "_insert_line_no="
setlocal DisableDelayedExpansion
for /f "usebackq tokens=*" %%o in (".ini_parse._tokens") do (
    set "_line=%%o"
    setlocal EnableDelayedExpansion
    for /f "tokens=1 delims=:" %%n in ("%%o") do (
        set "_line_no=%%n"
    )
    set "_line=!_line:*:=!"
    set "_line_stripped=!_line!"
    %strip:$args=_line_stripped%

    set "_struct="
    set "_key="

    if not defined _line_stripped (
        set "_struct=blank_line"
    ) else if "!_line_stripped:~0,1!" == "#" (
        set "_struct=comment"
    ) else if "!_line_stripped:~0,1!" == ";" (
        set "_struct=comment"
    ) else if "!_line_stripped:~0,1!!_line_stripped:~-1,1!" == "[]" (
        set "_struct=section"
    ) else (
        for /f "tokens=1* delims==" %%a in ("!_line_stripped!_") do (
            if not "%%b" == "" set "_struct=key-value"
        )
    )
    if "!_struct!" == "section" (
        set "_section=!_line_stripped:~1,-1!"
        %strip:$args=_section%
        if "!_section!" == "!_target_section!" (
            set "_match_section=true"
        ) else set "_match_section="
    )
    if "!_struct!,!_match_section!" == "key-value,true" (
        for /f "tokens=1 delims==" %%k in ("!_line_stripped!") do (
            set "_key=%%k"
            %strip:$args=_key%
            set "_value=!_line:*%%k=!"
            set "_value=!_value:~1!"
        )
        if "!_key!" == "!_target_key!" (
            set "_match_key=true"
        ) else set "_match_key="
    )

    if "!_action!,!_struct!" == "sections,section" (
        echo(!_section!
    )
    if "!_action!,!_match_section!,!_struct!" == "keys,true,key-value" (
        echo(!_key!
    )
    if "!_action!,!_match_section!,!_match_key!" == "get,true,true" (
        echo(!_value!
    )
    if "!_action!,!_match_section!" == "set,true" (
        if "!_struct!" == "key-value" (
            set "_insert_line_no=!_line_no!"
        )
        if "!_match_key!" == "true" (
            echo(!_line_no!
        )
    )
    if "!_action!,!_match_section!,!_match_key!" == "pop,true,true" (
        echo(!_line_no!:!_value!
    )
    set "_serialize="
    for %%v in (_match_section _insert_line_no) do (
        set _serialize=!_serialize! "%%v=!%%v!"
    )
    for /f "tokens=* delims=" %%a in ("!_serialize!") do (
        endlocal
        for %%v in (%%a) do set %%v
    )
)
setlocal EnableDelayedExpansion
if "!_action!" == "set" (
    echo end:!_insert_line_no!
)
exit /b 0
#+++

:ini_parse._return_value
for %%f in (".ini_parse._data") do (
    if "%%~zf" == "0" (
        if "!_action!" == "get" (
            exit /b 4
        )
        if "!_action!" == "pop" (
            exit /b 4
        )
    )
)
set "_multi_line="
for %%a in (sections keys) do (
    if "!_action!" == "%%a" (
        set "_multi_line=true"
    )
)
if not defined _multi_line (
    setlocal DisableDelayedExpansion

    for /f "usebackq tokens=* delims=" %%o in (".ini_parse._data") do (
        echo(%%o
    ) > ".ini_parse._result"

    for /f "usebackq tokens=* delims=" %%o in (".ini_parse._result") do (
        set "_line=%%o"
        setlocal EnableDelayedExpansion
        if "!_action!" == "pop" (
            set "_line=!_line:*:=!"
        )
        call :endlocal 1 1 _line:!_return_var!
        exit /b 0
    )
)
rem TODO: Handle special characters in section names
for %%r in ("!_return_var!") do (
    goto 2> nul
    endlocal
    set "%%~r="
    for /f "usebackq tokens=* delims=" %%o in (".ini_parse._data") do (
        if "%_action%" == "sections" (
            set "%%~r=!%%~r!%%o!LF!"
        )
        if "%_action%" == "keys" (
            set "%%~r=!%%~r!%%o!LF!"
        )
    )
)
exit /b 0
#+++

:ini_parse._edit_file
findstr /n "^^" "!_input_file!" > ".ini_parse._numbered" || (
    1>&2 echo%0: Fail to save editing preparations to file & exit /b 3
)
set "_target_line="
set "_append="
for /f "usebackq tokens=1* delims=:" %%a in (".ini_parse._data") do (
    if "%%a" == "end" (
        if not defined _target_line (
            set "_append=true"
            set "_target_line=%%b"
        )
    ) else set "_target_line=%%a"
)
if not defined _target_line (
    type "!_input_file!"
    if defined _target_section (
        echo=
        echo([!_target_section!]
    )
    echo(!_target_key!=!%_value_var%!
    exit /b 0
)
setlocal DisableDelayedExpansion
for /f "usebackq tokens=*" %%o in (".ini_parse._numbered") do (
    set "_line=%%o"
    setlocal EnableDelayedExpansion
    for /f "tokens=1 delims=:" %%n in ("%%o") do (
        set "_line_no=%%n"
    )
    set "_line=!_line:*:=!"
    if "!_line_no!" == "!_target_line!" (
        if defined _append (
            echo(!_line!
        )
        if "!_action!" == "set" (
            echo(!_target_key!=!%_value_var%!
        )
    ) else (
        echo(!_line!
    )
    endlocal
)
exit /b 0


:macroify <return_var> <input_file> <label>
if not defined ._shared.LF (
    set ._shared.LF=^
%=REQUIRED=%
%=REQUIRED=%
)
setlocal EnableDelayedExpansion
set "_return_var=%~1"
set "_input_file=%~f2"
set "_label=%~3"
cd /d "!tmp_dir!" 2> nul || cd /d "!tmp!"
call :functions_range _range "!_input_file!" "!_label!" || exit /b 3
call :readline "!_input_file!" !_range! 1:-1 > ".macroify" || exit /b 3
for /f "tokens=1-2 delims=:" %%a in ("!_range!") do (
    set /a "_lines=%%b - %%a - 1"
)
< ".macroify" (
    endlocal
    set "%_return_var%="
    for /l %%n in (1,1,%_lines%) do (
        set ".macroify._line="
        set /p ".macroify._line="
        if "!.macroify._line:~-1,1!" == "^" (
            set "%_return_var%=!%_return_var%!!.macroify._line:~0,-1!"
        ) else set "%_return_var%=!%_return_var%!!.macroify._line!!._shared.LF!"
    )
    set "%_return_var%=!%_return_var%:%%%%=%%!"
)
set ".macroify._line="
exit /b 0


:functions_range <return_var> <input_file> <label ...>
if not defined ._shared.TAB (
    for /f "delims= " %%t in ('robocopy /l . . /njh /njs') do set "._shared.TAB=%%t"
)
if not defined ._shared.CR (
    for /f %%a in ('copy /z "%ComSpec%" nul') do set "._shared.CR=%%a"
)
if not defined ._shared.LF (
    set ._shared.LF=^
%=REQUIRED=%
%=REQUIRED=%
)
setlocal EnableDelayedExpansion
set "_return_var=%~1"
set "_input_file=%~f2"
set "_labels=%~3"
set "_=!_labels!" & set "_labels= "
for %%l in (!_!) do set "_labels=!_labels!%%l "
for %%v in (_missing _ranges) do set "%%v=!_labels!"
for %%v in (_included _current _start _end) do set "%%v="
cd /d "!tmp_dir!" 2> nul || cd /d "!tmp!"
set "TAB=!._shared.TAB!"
set "CR=!._shared.CR!"
set "LF=!._shared.LF!"
set _search=^
    ^ /c:"^^[!TAB! @]*exit  */b.*!CR!*!LF!!CR!*!LF!" ^
    ^ /c:"^^[!TAB! @]*goto  *.*!CR!*!LF!!CR!*!LF!" ^
    ^ /c:"^^[!TAB! @]*:[^^: ]"
findstr /n /r !_search! "!_input_file!" > ".functions_range._tokens" 2> nul || (
    1>&2 echo%0: Cannot open file '!_input_file!' & exit /b 2
)
for /f "usebackq tokens=*" %%o in (".functions_range._tokens") do ( rem
) & for /f "tokens=1 delims=:" %%n in ("%%o") do (
    set "_line=%%o"
    set "_line=!_line:*:=!"
    for /f "tokens=* delims=@%TAB% " %%a in ("!_line!") do set "_line=%%a"
    if "!_line:~0,1!" == ":" (
        for /f "tokens=1 delims=:%TAB% " %%a in ("!_line!") do set "_line=%%a"
        for %%l in ("!_line!") do (
            if not "!_missing!" == "!_missing: %%~l = !" (
                if defined _current (
                    set "_ranges=!_ranges: %%~l = !"
                    set "_included=!_included! %%~l"
                ) else (
                    set "_current=%%~l"
                    set "_start=%%n"
                )
                set "_missing=!_missing: %%~l = !"
            )
        )
    ) else if defined _current for %%l in ("!_current!") do (
        set "_end=%%n"
        for %%r in (!_start!:!_end!) do set "_ranges=!_ranges: %%~l = %%r !"
        for %%v in (_current _start _end) do set "%%v="
    )
)
for %%l in (!_current!) do (
    for %%r in (!_start!:) do set "_ranges=!_ranges: %%l = %%r !"
)
if "!_missing:~1,1!" == "" (
    set "_missing="
) else (
    1>&2 echo%0: Label not found: !_missing!
    set "_missing=true"
)
for /f "tokens=1* delims=:" %%q in ("Q:!_ranges!") do (
    endlocal
    set "%_return_var%=%%r"
    if "%_missing%" == "true" exit /b 3
)
exit /b 0


:readline <input_file> <range> [offset] [substr]
setlocal EnableDelayedExpansion
set "_input_file=%~f1"
set "_range=%~2"
set "_offset=%~3"
set "_substr=%~4"
cd /d "!tmp_dir!" 2> nul || cd /d "!tmp!"
call :readline._adjust_range || ( 1>&2 echo%0: Invalid arguments & exit /b 2 )
if !_start! LEQ 0 set "_start=1"
if defined _end if !_start! GTR !_end! exit /b 0
if !_start! GTR 1 (
    set /a "_skip=!_start! - 1"
    set "_skip=skip=!_skip!"
) else set "_skip="
findstr /n "^^" "!_input_file!" > ".readline._numbered" || (
    1>&2 echo%0: Cannot open file '!_input_file!' & exit /b 2
)
setlocal DisableDelayedExpansion
for /f "usebackq %_skip% tokens=*" %%o in (".readline._numbered") do (
    set "_line=%%o"
    setlocal EnableDelayedExpansion
    set "_line=!_line:*:=!"
    if defined _substr set "_line=!_line:~%_substr%!"
    echo(!_line!
    endlocal
    for /f "tokens=1 delims=:" %%n in ("%%o") do if "%%n" == "%_end%" exit /b 0
)
exit /b 0
#+++

:readline._adjust_range
if not defined _range exit /b 2
set "_start="
set "_end="
for /f "tokens=1-2 delims=:" %%a in ("!_range!") do (
    if %%a LSS 1 exit /b 2
    if %%a GTR 2147483647 exit /b 2
    set /a "_start=%%a" || exit /b 2
    if not "%%b" == "" (
        if %%b LSS 1 exit /b 2
        if %%b GTR 2147483647 exit /b 2
        set /a "_end=%%b" || exit /b 2
    )
)
for /f "tokens=1-2 delims=:" %%a in ("!_offset!") do (
    set /a "_start+=%%a" || exit /b 2
    if defined _end if not "%%b" == "" set /a "_end+=%%b" || exit /b 2
)
exit /b 0


:strip <input_var> [characters]
if not defined ._shared.TAB (
    for /f "delims= " %%t in ('robocopy /l . . /njh /njs') do set "._shared.TAB=%%t"
)
setlocal EnableDelayedExpansion
set _args=$args
if "!_args!" == "$!!args" (
    set "_var=%~1"
    set "_chars=%~2"
) else (
    for /f "tokens=1*" %%a in ("!_args!") do (
        set "_var=%%a"
        set "_chars=%%b"
    )
)
set "TAB=!._shared.TAB!"
if not defined _chars set "_chars= !TAB!"
for /f "delims=" %%v in ("!_var!") do set "_value=_!%%v!"
for /f "delims=" %%a in ("!_chars:~0,1!") do (
    for /l %%n in (1,1,3) do (
    for /f "delims=" %%b in ("!_chars:~%%n,1!") do (
        set "_value=!_value:%%b=%%a!"
    ))
)
set "_value=!_value:~1!"
set "_ltrim=0"
set "_rtrim=0"
set "_to_trim=!_chars:~0,1!"
for /l %%n in (1,1,12) do set "_to_trim=!_to_trim!!_to_trim!"
for %%n in (4096 2048 1024 512 256 128 64 32 16 8 4 2 1) do (
    if "!_value:~0,%%n!" == "!_to_trim:~0,%%n!" (
        set /a "_ltrim+=%%n"
        set "_value=!_value:~%%n!"
    )
    if "!_value:~-%%n,%%n!" == "!_to_trim:~-%%n,%%n!" (
        set /a "_rtrim+=%%n"
        set "_value=!_value:~0,-%%n!"
    )
)
for /f "delims=" %%v in ("!_var!") do (
for /f "tokens=1-2" %%a in ("!_ltrim! !_rtrim!") do (
    endlocal
    if not "%%b" == "0" set "%%v=!%%v:~0,-%%b!"
    if not "%%a" == "0" set "%%v=!%%v:~%%a!"
))
exit /b 0


:input_path [-m message] [-b base_dir] [-e|-n] [-f|-d] [-o] [-w] <return_var>
setlocal EnableDelayedExpansion EnableExtensions
for %%v in (
    _return_var _message _base_dir _optional _warn_overwrite
    _check_options
) do set "%%v="
call :argparse --name %0 ^
    ^ "return_var:              set _return_var" ^
    ^ "[-m,--message MESSAGE]:  set _message" ^
    ^ "[-o,--optional]:         set _optional=true" ^
    ^ "[-b,--base-dir DIR]:     set _base_dir" ^
    ^ "[-w,--warn-overwrite]:   set _warn_overwrite=true" ^
    ^ "[-e,--exist]:            list _check_options= -e" ^
    ^ "[-n,--not-exist]:        list _check_options= -n" ^
    ^ "[-f,--file]:             list _check_options= -f" ^
    ^ "[-d,--directory]:        list _check_options= -d" ^
    ^ -- %* || exit /b 2
if defined _base_dir cd /d "!_base_dir!"
if not defined _message (
    if defined _optional (
        set "_message=Input !_return_var! (optional): "
    ) else set "_message=Input !_return_var!: "
)
call :input_path._loop || exit /b 4
if not defined user_input (
    endlocal
    set "%_return_var%="
    exit /b 3
)
call :endlocal 0 1 user_input:!_return_var!
exit /b 0
#+++

:input_path._loop
for /l %%# in (1,1,10) do for /l %%# in (1,1,10) do (
    set "user_input="
    set /p "user_input=!_message!"
    if defined user_input (
        call :check_path user_input !_check_options! && (
            if not defined _warn_overwrite exit /b 0
            if not exist "!user_input!" exit /b 0
            call :input_yesno _ --default N ^
                ^ --message "File already exist. Overwrite file? [y/N] " ^
                ^ && exit /b 0
        )
    ) else if defined _optional exit /b 0
)
echo%0: Too many invalid inputs
exit /b 1


:check_path [-e|-n] [-f|-d] <path_var>
setlocal EnableDelayedExpansion EnableExtensions
for %%v in (_require_attrib  _require_exist) do set "%%v="
call :argparse --name %0 ^
    ^ "path_var:            set _path_var" ^
    ^ "[-e,--exist]:        set _require_exist=true" ^
    ^ "[-n,--not-exist]:    set _require_exist=false" ^
    ^ "[-f,--file]:         set _require_attrib=-" ^
    ^ "[-d,--directory]:    set _require_attrib=d" ^
    ^ -- %* || exit /b 2
set "_path=!%_path_var%!"
if "!_path:~0,1!!_path:~-1,1!" == ^"^"^"^" set "_path=!_path:~1,-1!"
if not defined _path ( 1>&2 echo%0: Path not defined & exit /b 4 )
set "_temp=!_path!"
if "!_path:~1,1!" == ":" set "_temp=!_path:~0,1!!_path:~2!"
for /f tokens^=1-2*^ delims^=:?^"^<^>^| %%a in ("Q?_!_temp!_") do (
    if not "%%c" == "" ( 1>&2 echo%0: Invalid path characters & exit /b 4 )
)
for /f "tokens=1-2* delims=*" %%a in ("Q*_!_temp!_") do (
    if not "%%c" == "" ( 1>&2 echo%0: Wildcards are not allowed & exit /b 4 )
)
if "!_path:~1!" == ":" set "_path=!_path!\"
set "_file_exist=false"
for %%f in ("!_path!") do (
    set "_path=%%~ff"
    set "_attrib=%%~af"
)
if defined _attrib (
    set "_attrib=!_attrib:~0,1!"
    set "_file_exist=true"
)
if "!_attrib!" == "d" (
    for %%f in ("!_path!\.") do set "_path=%%~ff"
)
if defined _require_exist if not "!_file_exist!" == "!_require_exist!" (
    if "!_require_exist!" == "true" 1>&2 echo%0: Input does not exist
    if "!_require_exist!" == "false" 1>&2 echo%0: Input already exist
    exit /b 3
)
if "!_file_exist!" == "true" if defined _require_attrib if not "!_attrib!" == "!_require_attrib!" (
    if defined _require_exist (
        if "!_require_attrib!" == "d" 1>&2 echo%0: Input is not a folder
        if "!_require_attrib!" == "-" 1>&2 echo%0: Input is not a file
    ) else (
        if "!_require_attrib!" == "d" 1>&2 echo%0: Input must be a new or existing folder, not a file
        if "!_require_attrib!" == "-" 1>&2 echo%0: Input must be a new or existing file, not a folder
    )
    exit /b 3
)
for /f "tokens=* delims=" %%c in ("!_path!") do (
    endlocal
    set "%_path_var%=%%c"
)
exit /b 0


:input_yesno [-m message] [-y value] [-n value] [-d value] [return_var]
setlocal EnableDelayedExpansion EnableExtensions
for %%v in (_return_var _message) do set "%%v="
set "_yes_value=Y"
set "_no_value=N"
call :argparse --name %0 ^
    ^ "[return_var]:            set _return_var" ^
    ^ "[-m,--message MESSAGE]:  set _message" ^
    ^ "[-y,--yes VALUE]:        set _yes_value" ^
    ^ "[-n,--no VALUE]:         set _no_value" ^
    ^ "[-d,--default VALUE]:    set _default" ^
    ^ -- %* || exit /b 2
if not defined _message set "_message=Input !_return_var!? [y/n] "
call :input_yesno._loop || exit /b 4
set "_result="
if /i "!user_input:~0,1!" == "Y" set "_result=!_yes_value!"
if /i "!user_input:~0,1!" == "N" set "_result=!_no_value!"
for /f "tokens=* delims= eol=" %%r in ("_!_result!") do (
    endlocal
    if not "%_return_var%" == "" (
        set "%_return_var%=%%r"
        set "%_return_var%=!%_return_var%:~1!"
    )
    if /i "%user_input:~0,1%" == "Y" exit /b 0
    if /i "%user_input:~0,1%" == "N" exit /b 5
)
exit /b 1
#+++

:input_yesno._loop
for /l %%# in (1,1,10) do for /l %%# in (1,1,10) do (
    set "user_input="
    set /p "user_input=!_message!"
    if defined _default (
        if not defined user_input set "user_input=!_default!"
    )
    if /i "!user_input:~0,1!" == "Y" exit /b 0
    if /i "!user_input:~0,1!" == "N" exit /b 0
)
echo%0: Too many invalid inputs
exit /b 1


:argparse [-h] [-d] [-s] [-n NAME] <spec> ... -- %*
setlocal EnableDelayedExpansion
for %%v in (
    _stop_on_extra _help_syntax _dry_run _stop_nonopt _new_name
) do set "%%v="
set "_name=%0"
set "_name=!_name:~1!"
set LF=^
%=REQUIRED=%
%=REQUIRED=%
call :argparse._parse_opts %* || exit /b
if "!_new_name:~0,1!" == ":" set "_new_name=!_new_name:~1!"
if defined _help_syntax (
    echo usage: !_name! !_help_syntax! spec ... -- %%*
    echo=
    echo Spec syntax:
    echo     [flags] [name [...]]: ^<action^> ^<dest^>[=const]
    echo=
    echo Actions: set, list, help, end
    exit /b 0
)
call :argparse._parse_specs %* || exit /b 3
if defined _dry_run exit /b 0
if defined _new_name set "_name=!_new_name!"
call :argparse._parse_args %* || exit /b 4
call :argparse._capture_args || exit /b 4
exit /b 0
#+++

:argparse._parse_opts %*
::  -> _position + options
setlocal EnableDelayedExpansion
call :argparse._read_opt_spec || exit /b 2
set "_position=0"
set "_stop_on_extra=true"
call :argparse._parse_args %* || exit /b 3
set _actions=!_actions! "store_const:_position=!_position!"
call :argparse._capture_args || exit /b 3
exit /b 0
#+++

:argparse._parse_opt_spec
set "_position=0"
call :argparse._parse_specs ^
    ^ "[-h,--help]:             help _help_syntax" ^
    ^ "[-d,--dry-run]:          set _dry_run=true" ^
    ^ "[-s,--stop-nonopt]:      set _stop_nonopt=true" ^
    ^ "[-n,--name NAME]:        set _new_name" ^
    ^ -- || exit /b 2
exit /b 0
#+++

:argparse._read_opt_spec [return_prefix]
set "%~1_position=5"
set "%~1_spec_names="
set "%~1_spec_flags="
set "%~1_spec_flags=!%~1_spec_flags!-1|--| | |stop-opt-parse| | | | !LF!"
set "%~1_spec_flags=!%~1_spec_flags!0|-h,--help| | |help| |true| |_help_syntax!LF!"
set "%~1_spec_flags=!%~1_spec_flags!1|-d,--dry-run| | |set| |true|true|_dry_run=true!LF!"
set "%~1_spec_flags=!%~1_spec_flags!2|-s,--stop-nonopt| | |set| |true|true|_stop_nonopt=true!LF!"
set "%~1_spec_flags=!%~1_spec_flags!3|-n,--name|NAME| |set| |true| |_new_name!LF!"
set "%~1_spec_required= "
set "%~1_known_flags= -- -h --help -d --dry-run -s --stop-nonopt -n --name "
exit /b 0
#+++

:argparse._parse_specs %*
::  _position
::  -> _position _spec_names _spec_flags _spec_required _known_flags
set "_spec_names="
set "_spec_flags="
set "_spec_required= "
set "_known_flags= "
set "_spec_flags=!_spec_flags!-1|--| | |stop-opt-parse| | | | !LF!"
set "_known_flags=!_known_flags!-- "
call :argparse._parse_spec_loop %* || (
    call :argparse._error read_spec "!errorlevel!" >&2
    exit /b 3
)
exit /b 0
#+++

:argparse._parse_spec_loop %*
for /l %%n in (1,1,!_position!) do shift /1
set _value=%%1
for /l %%# in (1,1,20) do for /l %%# in (1,1,20) do (
    call set _value=%%1
    if not defined _value exit /b 2
    if "!_value!" == "--" (
        set /a "_position+=1"
        exit /b 0
    )
    call set _value=%%~1

    set "_argument="
    set "_action="
    set "_dest="
    for /f "tokens=1* delims=:" %%a in ("!_value!") do (
        set "_argument=%%a"
        for /f "tokens=1*" %%b in ("%%b") do (
            set "_action=%%b"
            set "_dest=%%c"
        )
    )
    set "_has_const="
    for /f "tokens=2 delims==" %%e in ("!_dest!.") do set "_has_const=true"

    if "!_argument:~0,1!!_argument:~-1,1!" == "[]" (
        set "_required="
        set "_argument=!_argument:~1,-1!"
    ) else set "_required=true"

    set "_flags="
    set "_consume_required=true"
    if "!_argument:~0,1!" == "-" (
        for /f "tokens=1*" %%f in ("!_argument!") do (
            set "_flags=%%f"
            set "_argument=%%g"
        )

        if "!_argument:~0,1!!_argument:~-1,1!" == "[]" (
            set "_consume_required="
            set "_argument=!_argument:~1,-1!"
        )
    )
    for /f "tokens=*" %%a in ("!_argument!") do set "_argument=%%a"

    if "!_argument:~-4,4!" == " ..." (
        set "_consume_many=true"
        set "_argument=!_argument:~0,-4!"
    ) else set "_consume_many="

    set "_metavar=!_argument!"

    call :argparse._validate_spec || exit /b

    if defined _required set "_spec_required=!_spec_required!!_position! "

    for %%v in (_flags _metavar _required _consume_many _consume_required _has_const) do (
        if not defined %%v set "%%v= "
    )

    set "_spec=!_position!|!_flags!|!_metavar!|!_required!|!_action!|!_consume_many!"
    set "_spec=!_spec!|!_consume_required!|!_has_const!|!_dest!"
    if "!_flags!" == " " (
        set "_spec_names=!_spec_names!!_spec!!LF!"
    ) else (
        set "_spec_flags=!_spec_flags!!_spec!!LF!"
    )
    set /a "_position+=1"
    shift /1
)
exit /b 1
#+++

:argparse._validate_spec
if not defined _flags (
    if not defined _metavar exit /b 4
)
if defined _metavar (
    if "!_metavar:~0,1!" == "[" exit /b 11
    if "!_metavar:~-1,1!" == "]" exit /b 11
    if "!_metavar:~0,1!" == "-" exit /b 12
    if "!_metavar:~-3,3!" == "..." exit /b 13
)
for %%f in (!_flags!) do (
    set "_flag=%%f"
    if not "!_flag:~0,1!" == "-" exit /b 21
    if not "!_flag:~0,2!" == "--" (
        if not "!_flag:~2!" == "" exit /b 24
        if not "!_flag:~1!" == "" (
            for /f "tokens=1* delims=0123456789" %%a in ("!_flag!") do (
                if "%%a%%b" == "-" exit /b 22
            )
        )
    )
    if not "!_known_flags: %%f = !" == "!_known_flags!" exit /b 23
    set "_known_flags=!_known_flags!%%f "
)

set "_valid_actions="
if defined _metavar (
    if defined _flags (
        if defined _consume_many (
            rem Pattern: "--flag METAVAR ..."
            set "_valid_actions=list"
        ) else (
            rem Pattern: "--flag METAVAR"
            set "_valid_actions=set list"
        )
    ) else (
        if defined _consume_many (
            rem Pattern: "METAVAR ..."
            set "_valid_actions=list"
            rem append + const
        ) else (
            rem Pattern: "METAVAR"
            set "_valid_actions=set"
            rem store + const
        )
    )
) else (
    rem Pattern: "--flag"
    set "_valid_actions=set list help end"
)
set "_action_valid="
for %%a in (!_valid_actions!) do (
    if "%%a" == "!_action!" set "_action_valid=true"
)
if not defined _action_valid exit /b 40

if not defined _dest exit /b 50
if defined _has_const (
    if defined _metavar if defined _consume_required exit /b 52
    if "!_action!" == "help" exit /b 52
) else (
    if not defined _metavar if not "!_action!" == "help" exit /b 51
)
exit /b 0
#+++

:argparse._parse_args %*
::  _position _spec_names _spec_flags _spec_required _stop_on_extra
::  -> _position _actions
set "_arg_start_pos=!_position!"
set "_actions="
set "_parse_opt=true"
set "_consume_action="
set "_new_spec="
set "_surpress_validation="
set "_spec_names_remaining=!_spec_names!"
call :argparse._parse_arg_loop %* || (
    set "_exit_code=!errorlevel!"
    call :argparse._error parse_args "!errorlevel!" >&2
    exit /b !_exit_code!
)
if defined _no_consume_action (
    set _actions=!_actions! !_no_consume_action!
)
if defined _surpress_validation (
    exit /b 0
)
for /f "tokens=*" %%a in ("!_spec_required!") do set "_spec_required=%%a"
if defined _spec_required (
    set "_exit_code=5"
    call :argparse._error parse_args "!_exit_code!" >&2
    exit /b !_exit_code!
)
exit /b 0
#+++

:argparse._parse_arg_loop %*
for /l %%i in (1,1,!_position!) do shift /1
for /l %%# in (1,1,32) do for /l %%# in (1,1,32) do (
    call set _value=%%1
    if not defined _value (
        if defined _consume_action (
            if defined _consume_required exit /b 4
        )
        exit /b 0
    )
    set "_is_flag="
    if defined _parse_opt (
        if "!_value:~0,1!" == "-" (
            if "!_value!" == "-" set "_is_flag=true"
            for /f "tokens=* delims=0123456789" %%l in ("!_value:~1!.") do if not "%%l" == "." (
                set "_is_flag=true"
            )
        )
    )
    if defined _is_flag (
        set "_new_spec="
        for /f "tokens=* delims=" %%s in ("!_spec_flags!") do if not defined _new_spec (
            for /f "tokens=2 delims=|" %%b in ("%%s") do (
                for %%f in (%%b) do (
                    if "%%f" == "!_value!" set "_new_spec=%%s"
                )
            )
        )
        if not defined _new_spec exit /b 2
    ) else (
        if not defined _consume_action (
            if defined _stop_nonopt (
                if defined _parse_opt set "_parse_opt="
            )
            for /f "tokens=* delims=" %%s in ("!_spec_names_remaining!") do if not defined _new_spec (
                set "_new_spec=%%s"
            )
            if not defined _new_spec (
                if defined _stop_on_extra exit /b 0
                exit /b 3
            )
            set _spec_names_remaining=!_spec_names_remaining:*^%LF%%LF%=!
        )
    )
    if defined _new_spec (
        if defined _consume_action (
            if defined _consume_required exit /b 4
            if defined _no_consume_action (
                set _actions=!_actions! !_no_consume_action!
            )
        )
        if defined _is_flag (
            set "_flag_used=!_value!"
        ) else set "_flag_used="

        for /f "tokens=1-8* delims=|" %%a in ("!_new_spec!") do (
            set "_spec_id=%%a"
            set "_flags=%%b"
            set "_metavar=%%c"
            set "_required=%%d"
            set "_action=%%e"
            set "_consume_many=%%f"
            set "_consume_required=%%g"
            set "_has_const=%%h"
            set "_dest=%%i"
        )
        for %%v in (_flags _metavar _required _consume_required _consume_many _has_const) do (
            if "!%%v!" == " " set "%%v="
        )
        set "_new_spec="

        set "_consume_action="
        set "_no_consume_action="
        for %%a in (set list) do if "!_action!" == "%%a" (
            if defined _metavar (
                if defined _has_const (
                    set _no_consume_action="store_const:!_dest!"
                    for /f "tokens=1 delims==" %%a in ("!_dest!") do (
                        set "_dest=%%a"
                    )
                )
                if defined _flags (
                    set _actions=!_actions! shift
                )
            )
        )
        if "!_action!" == "set" (
            if defined _metavar (
                set _consume_action="store:!_dest!" shift
            ) else (
                set _actions=!_actions! "store_const:!_dest!" shift
            )
        )
        if "!_action!" == "list" (
            if defined _metavar (
                set _consume_action="append:!_dest!" shift
            ) else (
                set _actions=!_actions! "append_const:!_dest!" shift
            )
        )
        if "!_action!" == "help" (
            call :argparse._generate_help _syntax
            set _actions="store_const:!_dest!=!_syntax!"
            set "_surpress_validation=true"
            exit /b 0
        )
        if "!_action!" == "end" (
            set _actions="store_const:!_dest!"
            set "_surpress_validation=true"
            exit /b 0
        )
        if "!_action!" == "stop-opt-parse" (
            set _actions=!_actions! shift
            set "_parse_opt="
        )

        if defined _required (
            for %%i in (!_spec_id!) do (
                set "_spec_required=!_spec_required: %%i = !"
            )
        )
    )

    if not defined _is_flag if defined _consume_action (
        set _actions=!_actions! !_consume_action!
        if defined _consume_required set "_consume_required="
        if defined _no_consume_action set "_no_consume_action="
        if not defined _consume_many set "_consume_action="
    )
    shift /1
    set /a "_position+=1"
)
exit /b 1
#+++

:argparse._capture_args $_actions
(
    for /l %%i in (1,1,2) do goto 2> nul
    for %%i in (%_actions%) do ( rem
    ) & for /f "tokens=1* delims=:" %%c in ("%%~i") do (
        if /i "%%c" == "append" (
            call set %%d=^!%%d^!%%1 %=END=%
            set "%%d=!%%d:^^=^!"
        )
        if /i "%%c" == "store" (
            call set "%%d=.%%~1"
            set "%%d=!%%d:^^=^!"
            set "%%d=!%%d:~1!"
        )
        if /i "%%c" == "append_const" (
            for /f "tokens=1* delims==" %%v in ("%%d") do set "%%v=!%%v!%%w "
        )
        if /i "%%c" == "store_const" set "%%d"
        if /i "%%c" == "shift" shift /1
    )
    ( call )
)
exit /b 2
#+++

:argparse._generate_help <return_var>
setlocal EnableDelayedExpansion
set "_return_var=%~1"
set "_result="
for /f "tokens=1-6* delims=|" %%a in ("!_spec_flags!!_spec_names!") do (
    if %%a GEQ 0 (
        call :argparse._get_spec "%%a"
        set "_result=!_result! !_full_syntax!"
    )
)
set "_result=!_result:~1!"
for /f "tokens=1* delims=:" %%q in ("Q:!_result!") do (
    endlocal
    set "%_return_var%=%%r"
)
exit /b 0
#+++

:argparse._error   <context> <exit_code>
setlocal EnableDelayedExpansion
set "_context=%~1"
set "_exit_code=%~2"
set _e=) else if "!_exit_code!" == "$n" (
if "!_context!" == "read_spec" (
    echo !_name!: Invalid spec: "!_value!"
    if "!_exit_code!" == "0" ( rem No error
    %_e:$n=1% echo Unexpected error occurred
    %_e:$n=2% echo Missing -- seperator
    %_e:$n=3% echo No specs were provided
    %_e:$n=4% echo Missing name or flag
    %_e:$n=11% echo Incorrect use of '[]' ^(e.g. usage: '[-u]', '[-u [NAME ...]]'^)
    %_e:$n=12% echo Flags should be seperated by coma, not space ^(e.g.: -u,--user^)
    %_e:$n=13% echo Unexpected use of '...'. It should only be used after the argument name.
    %_e:$n=21%
        if "!_flag:~1!" == "" (
            echo Flag '!_flag!' must start with '-'
        ) else echo Flag '!_flag!' must start with '--'
    %_e:$n=22% echo Number short flags are not supported
    %_e:$n=23% echo Duplicate flag: '!_flag!'
    %_e:$n=24%
        echo Short flag must contain only 1 character ^(e.g.: use '!_flag:~0,2!' or '-!_flag!'^)
    %_e:$n=40% echo Expected action {!_valid_actions!}, got: '!_action!'
    %_e:$n=50% echo Missing destination variable
    %_e:$n=51% echo Missing const
    %_e:$n=52% echo Unexpected const
    ) else echo Got error code !_exit_code!
) else if "!_context!" == "parse_args" (
    set /a "_arg_pos=!_position! - !_arg_start_pos!"
    if "!_exit_code!" == "0" ( rem No error
    %_e:$n=1% echo !_name!: Unexpected error occurred at argument !_arg_pos!: !_value!
    %_e:$n=2% echo !_name!: Unknown flag: !_value!
    %_e:$n=3% echo !_name!: Unexpected positional argument: !_value!
    %_e:$n=4% echo !_name!: Flag '!_flag_used!' requires argument '!_metavar!'
    %_e:$n=5%
        set "_missing_specs="
        for %%i in (!_spec_required!) do (
            call :argparse._get_spec %%i
            set "_missing_specs=!_missing_specs!, !_display!"
        )
        set "_missing_specs=!_missing_specs:~2!"
        echo !_name!: Missing required arguments: !_missing_specs!
    ) else echo !_name!: Error !_exit_code! at argument !_arg_pos!: !_value!
) else (
    echo !_name!: At '!_context!', got error code !_exit_code! at position !_position!: !_value!
)
exit /b 0
#+++

:argparse._get_spec <spec_id>
set "_spec_id="
for /f "tokens=1-7* delims=|" %%a in ("!_spec_names!!_spec_flags!") do (
    if "%~1" == "%%a" (
        set "_spec_id=%%a"
        set "_flags=%%b"
        set "_metavar=%%c"
        set "_required=%%d"
        set "_action=%%e"
        set "_consume_many=%%f"
        set "_consume_required=%%g"
        set "_dest=%%h"
        for %%v in (_flags _metavar _required _consume_required _consume_many) do (
            if "!%%v!" == " " set "%%v="
        )

        set "_full_syntax="
        if defined _metavar (
            set "_full_syntax=!_metavar!"
            if defined _consume_many set "_full_syntax=!_full_syntax! ..."
        )
        if defined _flags (
            set "_flag_count=0"
            set "_flags_choice="
            for %%f in (!_flags!) do (
                set "_flags_choice=!_flags_choice!|%%f"
                set /a "_flag_count+=1"
            )
            set "_flags_choice=!_flags_choice:~1!"
            set "_need_parenthesis="
            if !_flag_count! GTR 1 (
                if defined _metavar set "_need_parenthesis=true"
                if defined _required set "_need_parenthesis=true"
            )
            set "_flags_syntax=!_flags_choice!"
            if defined _need_parenthesis (
                set "_flags_syntax=(!_flags_syntax!)"
            )
            if defined _metavar (
                if not defined _consume_required (
                    set "_full_syntax=[!_full_syntax!]"
                )
                set "_full_syntax=!_flags_syntax! !_full_syntax!"
            ) else set "_full_syntax=!_flags_syntax!"
        )
        if not defined _required set "_full_syntax=[!_full_syntax!]"

        set "_display="
        if defined _flags (
            for %%f in (!_flags!) do (
                if not defined _display set "_display=%%f"
            )
        ) else set "_display=!_metavar!"
    )
)
if not defined _spec_id exit /b 2
exit /b 0


:endlocal <exit_count> <endlocal_count> <old[:new]> ...
setlocal EnableDelayedExpansion
set LF=^
%=REQUIRED=%
%=REQUIRED=%
set "_exit_count="
set "_endlocal_count="
set "_content=endlocal!LF!"
for %%v in (%*) do for /f "tokens=1-2 delims=:" %%a in ("%%~v:%%~v") do (
    if not defined _exit_count (
        set "_exit_count=%%~v"
    ) else if not defined _endlocal_count (
        set "_endlocal_count=%%~v"
    ) else (
        set "_value=#!%%a!"
        set "_value=!_value:\=\\!"
        set "_value=!_value:+=++!"
        set _value=!_value:"=\+22!
        set "_value=!_value:^=\+5E!"
        set _value=!_value:^
%=REQUIRED=%
=\+0A!
        call set "_value=%%_value:^!=\+21%%"
        set "_content=!_content!%%b=!_value!!LF!"
    )
)
for /f "tokens=* delims= eol=" %%a in ("!_content!") do ^
for /f "tokens=1 delims==" %%r in ("%%a") do ^
if "%%a" == "endlocal" (
    for /l %%i in (0,1,%_exit_count%) do goto 2> nul
    for /l %%i in (1,1,%_endlocal_count%) do endlocal
) else (
    set "%%a"
    if "!!" == "" (
        setlocal EnableDelayedExpansion
        set "_de=Enable"
    ) else (
        setlocal EnableDelayedExpansion
        set "_de=Disable"
    )
    for %%e in (!_de!) do (
        if "%%e" == "Enable" (
            endlocal
        )
        set "%%r=!%%r!"
        call set "%%r=%%%%r:\+21=^!%%"
        set %%r=!%%r:\+0A=^
%=REQUIRED=%
!
        set "%%r=!%%r:\+5E=^!"
        set %%r=!%%r:\+22="!
        set "%%r=!%%r:\\=\!"
        set "%%r=!%%r:++=+!"
        set "%%r=!%%r:~1!"
        if "%%e" == "Disable" (
            for /f "tokens=* delims= eol=" %%v in ("!%%r!") do (
                endlocal
                set "%%r=%%v"
            )
        )
    )
)
exit /b 0
