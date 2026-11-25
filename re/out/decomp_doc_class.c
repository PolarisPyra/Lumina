=== CRuntimeClass 140393370
=== uses 140393370 @ FUN_1400bfba0 1400bfba0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400bfba0(undefined8 param_1,undefined8 *param_2)

{
  int *piVar1;
  short *psVar2;
  short sVar3;
  short *psVar4;
  char cVar5;
  int iVar6;
  undefined8 *puVar7;
  longlong lVar8;
  longlong *plVar9;
  short *psVar10;
  longlong *plVar11;
  undefined8 uVar12;
  undefined8 ****ppppuVar13;
  short *psVar14;
  undefined8 uVar15;
  undefined4 uVar16;
  undefined4 extraout_XMM0_Da;
  undefined1 auStack_a8 [32];
  longlong local_88;
  undefined8 ****local_80;
  undefined8 uStack_78;
  undefined8 local_70;
  ulonglong local_68;
  longlong local_60;
  undefined8 *local_58;
  undefined8 local_50;
  undefined8 uStack_48;
  undefined8 local_40;
  undefined8 uStack_38;
  undefined8 local_30;
  undefined8 uStack_28;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  uVar12 = 0;
  local_50 = 0;
  uStack_48 = 0;
  local_40 = 0;
  uStack_38 = 0;
  local_30 = 0;
  uStack_28 = 0;
  local_58 = param_2;
  CStdioFile::CStdioFile((CStdioFile *)&local_50);
  uVar15 = 0;
  FUN_1400034a0(&local_80,param_2);
  ppppuVar13 = &local_80;
  if (7 < local_68) {
    ppppuVar13 = local_80;
  }
  iVar6 = FUN_14012c3c8(&local_50,ppppuVar13,0x8000,0);
  uVar16 = FUN_140002a40(&local_80);
  if (iVar6 == 0) {
    puVar7 = (undefined8 *)FUN_1400c0ae0(uVar16,&local_60,0x15d);
    FUN_140100198(*puVar7,0x10,0);
    LOCK();
    piVar1 = (int *)(local_60 + -8);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 < 2) {
      (**(code **)(**(longlong **)(local_60 + -0x18) + 8))();
    }
    CStdioFile::Abort((CStdioFile *)&local_50);
    goto LAB_1400bfeb7;
  }
  lVar8 = (**(code **)(*DAT_1404068e0 + 0x100))(DAT_1404068e0,0,0,1);
  if (lVar8 == 0) {
    puVar7 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Da,&local_60,0x15e);
    FUN_140100198(*puVar7,0x10,0);
    LOCK();
    piVar1 = (int *)(local_60 + -8);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 < 2) {
      (**(code **)(**(longlong **)(local_60 + -0x18) + 8))();
    }
    goto LAB_1400bfeb7;
  }
  plVar9 = (longlong *)FUN_1401338c4(&PTR_s_CMargreteDoc_140393370,lVar8);
  cVar5 = FUN_1400d1150(plVar9,&local_50);
  if (cVar5 == '\0') goto LAB_1400bfeb7;
  local_60 = (**(code **)(*plVar9 + 0xd0))(plVar9);
  while (local_60 != 0) {
    lVar8 = (**(code **)(*plVar9 + 0xd8))(plVar9,&local_60);
    iVar6 = FUN_140133964(lVar8,&PTR_s_CMargreteView_140393b70);
    if (iVar6 != 0) {
      *(undefined4 *)(*(longlong *)(lVar8 + 0xf8) + 0x44) =
           *(undefined4 *)(*(longlong *)(*(longlong *)(lVar8 + 0xe8) + 0x180) + 800);
    }
  }
  puVar7 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar7 = (undefined8 *)*param_2;
  }
  psVar2 = (short *)((longlong)puVar7 + param_2[2] * 2);
  psVar10 = (short *)FUN_14000cac0(puVar7,psVar2);
  psVar14 = psVar2;
  if (psVar10 != psVar2) {
    do {
      psVar4 = psVar2;
      if ((*psVar10 != 0x5c) && (*psVar10 != 0x2f)) break;
      psVar10 = psVar10 + 1;
    } while (psVar10 != psVar2);
    do {
      psVar14 = psVar4;
      if (psVar10 == psVar14) break;
      sVar3 = psVar14[-1];
      if ((sVar3 == 0x5c) || (psVar4 = psVar14 + -1, sVar3 == 0x2f)) break;
    } while( true );
  }
  local_80 = (undefined8 ****)0x0;
  uStack_78 = 0;
  local_70 = 0;
  local_68 = 0;
  FUN_140003b50(&local_80,psVar14,(longlong)psVar2 - (longlong)psVar14 >> 1);
  ppppuVar13 = &local_80;
  if (7 < local_68) {
    ppppuVar13 = local_80;
  }
  plVar11 = (longlong *)FUN_140101490();
  if (plVar11 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_88 = (**(code **)(*plVar11 + 0x18))(plVar11);
  local_88 = local_88 + 0x18;
  if (ppppuVar13 == (undefined8 ****)0x0) {
    lVar8 = 0;
LAB_1400bfe13:
    FUN_140005a10(&local_88,ppppuVar13,lVar8);
  }
  else {
    if ((undefined8 ****)0xffff < ppppuVar13) {
      lVar8 = -1;
      do {
        lVar8 = lVar8 + 1;
      } while (*(short *)((longlong)ppppuVar13 + lVar8 * 2) != 0);
      goto LAB_1400bfe13;
    }
    FUN_140005890(&local_88,(ulonglong)ppppuVar13 & 0xffff);
  }
  plVar11 = (longlong *)FUN_14010423c();
  if (plVar11 != (longlong *)0x0) {
    uVar12 = (**(code **)(*plVar11 + 0xe8))(plVar11);
  }
  FUN_1400d3270(plVar9,uVar12,&local_88);
  LOCK();
  piVar1 = (int *)(local_88 + -8);
  iVar6 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar6 < 2) {
    (**(code **)(**(longlong **)(local_88 + -0x18) + 8))();
  }
  FUN_140002a40(&local_80);
  uVar15 = 1;
LAB_1400bfeb7:
  FUN_14012c1c8(&local_50);
  FUN_14012c04c(&local_50);
  FUN_140002a40(param_2);
  return uVar15;
}


=== uses 140393370 @ FUN_1400bd390 1400bd390

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_1400bd390(longlong *param_1)

{
  longlong *plVar1;
  wchar_t wVar2;
  bool bVar3;
  DWORD DVar4;
  BOOL BVar5;
  int iVar6;
  uint uVar7;
  HRESULT HVar8;
  undefined4 uVar9;
  LPWSTR pWVar10;
  longlong lVar11;
  undefined8 uVar12;
  HMODULE hModule;
  FARPROC pFVar13;
  LPCWSTR pWVar14;
  longlong *plVar15;
  undefined8 *puVar16;
  CSingleDocTemplate *pCVar17;
  ulong *puVar18;
  short *psVar19;
  LPCWSTR ******pszPath;
  longlong *plVar20;
  bool bVar21;
  undefined8 uVar22;
  bool bVar23;
  undefined1 auStackY_3c8 [32];
  LPCWSTR ******local_388;
  undefined8 uStack_380;
  undefined8 local_378;
  ulonglong local_370;
  LPWSTR local_368;
  CSingleDocTemplate *local_360;
  INITCOMMONCONTROLSEX local_358;
  MSG local_350;
  undefined8 local_320;
  undefined8 uStack_318;
  undefined4 local_310;
  undefined4 local_30c;
  undefined4 local_308;
  undefined4 local_304;
  undefined8 local_300;
  undefined8 local_2f8;
  undefined4 local_2f0;
  undefined **local_2e8;
  undefined8 uStack_2e0;
  undefined8 local_2d8;
  undefined8 uStack_2d0;
  undefined8 local_2c8;
  undefined8 uStack_2c0;
  undefined8 local_2b8;
  undefined8 uStack_2b0;
  undefined8 local_2a8;
  wchar_t *pwStack_2a0;
  wchar_t *local_298;
  ulonglong uStack_290;
  undefined8 local_288;
  undefined4 local_278;
  undefined1 local_274 [220];
  undefined1 local_198 [8];
  undefined4 local_190;
  undefined4 local_18c;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 local_60;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStackY_3c8;
  uVar22 = 0;
  local_358.dwSize = 0;
  if (1 < (int)param_1[0x13] - 2U) {
    *(undefined4 *)(param_1 + 0x13) = 0xffffffff;
  }
  pWVar10 = (LPWSTR)thunk_FUN_1400f3188(0x208);
  local_368 = pWVar10;
  lVar11 = FUN_1401297ac();
  DVar4 = GetModuleFileNameW(*(HMODULE *)(lVar11 + 0x10),pWVar10,0x104);
  if (DVar4 == 0) {
LAB_1400bdf5c:
    if (pWVar10 != (LPWSTR)0x0) {
      FUN_140004c40(pWVar10,2);
    }
    return 0;
  }
  lVar11 = -1;
  do {
    lVar11 = lVar11 + 1;
  } while (pWVar10[lVar11] != L'\0');
  local_78 = 0;
  uStack_70 = 0;
  local_68 = 0;
  local_60 = 0;
  FUN_140003b50(&local_78,pWVar10);
  uVar12 = FUN_14000c860(&local_78,&local_388);
  FUN_140003010(param_1 + 0x70,uVar12);
  FUN_140002a40(&local_388);
  FUN_140002a40(&local_78);
  if (pWVar10 != (LPWSTR)0x0) {
    FUN_140004c40(pWVar10,2);
  }
  pWVar10 = (LPWSTR)thunk_FUN_1400f3188();
  local_360 = (CSingleDocTemplate *)pWVar10;
  BVar5 = SHGetSpecialFolderPathW((HWND)0x0,pWVar10,0x1a,0);
  if (BVar5 == 0) {
    local_78 = 0;
    uStack_70 = 0;
    local_68 = 0;
    local_60 = 0;
    FUN_140003b50(&local_78,L"config",6);
    uVar12 = FUN_14000ce10(&local_388,param_1 + 0x70,&local_78);
    FUN_140003010(param_1 + 0x74,uVar12);
    FUN_140002a40(&local_388);
    FUN_140002a40(&local_78);
  }
  else {
    lVar11 = -1;
    do {
      lVar11 = lVar11 + 1;
    } while (pWVar10[lVar11] != L'\0');
    local_388 = (LPCWSTR ******)0x0;
    uStack_380 = 0;
    local_378 = 0;
    local_370 = 0;
    FUN_140003b50(&local_388,pWVar10);
    FUN_140003010(param_1 + 0x74,&local_388);
    FUN_140002a40(&local_388);
  }
  bVar21 = false;
  local_388 = (LPCWSTR ******)0x0;
  uStack_380 = 0;
  local_378 = 0;
  local_370 = 0;
  FUN_140003b50(&local_388,L"Margrete",8);
  local_78 = 0;
  uStack_70 = 0;
  local_68 = 0;
  local_60 = 0;
  FUN_140003b50(&local_78,L"inonote",7);
  uVar12 = FUN_14000ce10(&local_350,&local_78);
  FUN_14000cbd0(param_1 + 0x74,uVar12);
  FUN_140002a40(&local_350);
  FUN_140002a40(&local_78);
  FUN_140002a40(&local_388);
  FUN_1400034a0(&local_388,param_1 + 0x74);
  pszPath = (LPCWSTR ******)&local_388;
  if (7 < local_370) {
    pszPath = local_388;
  }
  iVar6 = SHCreateDirectoryExW((HWND)0x0,(LPCWSTR)pszPath,(SECURITY_ATTRIBUTES *)0x0);
  FUN_140002a40(&local_388);
  if (((iVar6 != 0x50) && (iVar6 != 0xb7)) && (iVar6 != 0)) goto LAB_1400bdf5c;
  if (pWVar10 != (LPWSTR)0x0) {
    FUN_140004c40(pWVar10,2);
  }
  hModule = LoadLibraryW(L"uxtheme.dll");
  pFVar13 = GetProcAddress(hModule,(LPCSTR)0x87);
  (*pFVar13)(2);
  FreeLibrary(hModule);
  FUN_1400be4a0(param_1);
  local_388 = (LPCWSTR ******)0x0;
  uStack_380 = 0;
  local_378 = 0;
  local_370 = 0;
  FUN_140003b50(&local_388,L"conf",4);
  pWVar14 = (LPCWSTR)FUN_14000ce10(&local_350,param_1 + 0x74,&local_388);
  if (7 < *(ulonglong *)(pWVar14 + 0xc)) {
    pWVar14 = *(LPCWSTR *)pWVar14;
  }
  GetPrivateProfileStringW(L"app",L"lang",L"ja_JP",(LPWSTR)&local_78,0x20,pWVar14);
  FUN_140002a40(&local_350);
  FUN_140002a40(&local_388);
  plVar1 = param_1 + 0x78;
  FUN_14000cf80(plVar1,&DAT_140392a18,5);
  plVar15 = (longlong *)param_1[0x91];
  plVar20 = (longlong *)*plVar15;
  if (plVar20 != plVar15) {
LAB_1400bd790:
    pWVar14 = (LPCWSTR)(plVar20 + 6);
    if (7 < (ulonglong)plVar20[9]) {
      pWVar14 = *(LPCWSTR *)pWVar14;
    }
    iVar6 = StrCmpW((LPCWSTR)&local_78,pWVar14);
    if (iVar6 != 0) goto code_r0x0001400bd7af;
    lVar11 = -1;
    do {
      lVar11 = lVar11 + 1;
    } while (*(short *)((longlong)&local_78 + lVar11 * 2) != 0);
    FUN_14000cf80(plVar1,&local_78);
  }
LAB_1400bd7ea:
  local_358.dwSize = 8;
  local_358.dwICC = 0xff;
  InitCommonControlsEx(&local_358);
  FUN_14016c2c8();
  FUN_1401677a0(param_1);
  uVar12 = FUN_1400bedf0(param_1);
  plVar15 = plVar1;
  if (7 < (ulonglong)param_1[0x7b]) {
    plVar15 = (longlong *)*plVar1;
  }
  if (param_1[0x7a] == 5) {
    psVar19 = &DAT_140392a18;
    lVar11 = 5;
    do {
      if (*(short *)((longlong)psVar19 + (longlong)(plVar15 + -0x28072543)) != *psVar19)
      goto LAB_1400bd8b7;
      psVar19 = psVar19 + 1;
      lVar11 = lVar11 + -1;
    } while (lVar11 != 0);
  }
  else {
LAB_1400bd8b7:
    plVar15 = (longlong *)FUN_1400c0ae0(uVar12,&local_368,10000);
    bVar21 = true;
    lVar11 = 0;
    do {
      wVar2 = *(wchar_t *)(*plVar15 + lVar11 * 2);
      bVar23 = (ushort)wVar2 < (ushort)L"RESOURCE_V1"[lVar11];
      if ((wVar2 != L"RESOURCE_V1"[lVar11]) ||
         (wVar2 = *(wchar_t *)(*plVar15 + 2 + lVar11 * 2),
         bVar23 = (ushort)wVar2 < (ushort)L"RESOURCE_V1"[lVar11 + 1],
         wVar2 != L"RESOURCE_V1"[lVar11 + 1])) {
        uVar7 = -(uint)bVar23 | 1;
        goto LAB_1400bd90c;
      }
      lVar11 = lVar11 + 2;
    } while (lVar11 != 0xc);
    uVar7 = 0;
LAB_1400bd90c:
    if (uVar7 != 0) {
      bVar23 = true;
      goto LAB_1400bd856;
    }
  }
  bVar23 = false;
LAB_1400bd856:
  if (bVar21) {
    LOCK();
    pWVar10 = local_368 + -4;
    iVar6 = *(int *)pWVar10;
    *(int *)pWVar10 = *(int *)pWVar10 + -1;
    UNLOCK();
    if (iVar6 < 2) {
      (**(code **)(**(longlong **)(local_368 + -0xc) + 8))();
    }
  }
  if (bVar23) {
    FUN_140100198(&DAT_140392a30,0x10,0);
    FUN_14000cf80(plVar1,&DAT_140392a18,5);
    FUN_1400bf1c0(param_1);
    return 0;
  }
  FUN_14016b4f4(param_1,0);
  SetRegistryKey(param_1,L"inonote");
  if (param_1[0x1b] != 0) {
    FUN_1402ad344();
  }
  puVar16 = (undefined8 *)FUN_1400344a0(&local_350,L"Margrete2_",plVar1);
  if (7 < (ulonglong)puVar16[3]) {
    puVar16 = (undefined8 *)*puVar16;
  }
  lVar11 = FUN_1402afabc(puVar16);
  param_1[0x1b] = lVar11;
  FUN_140002a40(&local_350);
  FUN_1400bf290(param_1);
  FUN_140167924(param_1,DAT_14040674c);
  iVar6 = GdiplusStartup(param_1 + 0x9b,param_1 + 0x98,0);
  if (iVar6 != 0) {
    FUN_140100198(&DAT_140392b20,0x10,0);
    return 0;
  }
  HVar8 = BufferedPaintInit();
  if (HVar8 != 0) {
    FUN_140100198(&DAT_140392b80,0x10,0);
    return 0;
  }
  FUN_1402d2e00(local_274,0,500);
  local_278 = 0x1f8;
  SystemParametersInfoW(0x29,0x1f8,&local_278,0);
  bVar23 = true;
  bVar21 = true;
  if (DAT_140403360 == 0) {
    AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
    DAT_140403360 = 1;
  }
  FUN_14012422c(&DAT_140403360,local_198,1);
  local_18c = 900;
  local_190 = 0xa8c;
  if (DAT_140403360 == 0) {
    AFX_GLOBAL_DATA::Initialize((AFX_GLOBAL_DATA *)&DAT_140403360);
    DAT_140403360 = 1;
  }
  FUN_14012422c(&DAT_140403360,local_198,0);
  FUN_1401694f0(param_1);
  FUN_140169548(param_1);
  FUN_1401695fc(param_1);
  local_320 = _DAT_1403988e0;
  uStack_318 = _UNK_1403988e8;
  local_310 = 1;
  local_30c = 1;
  local_304 = 200;
  local_300 = 0xffffffffffffffff;
  local_2f8 = 0xffffffffffffffff;
  local_2f0 = 0xffffffff;
  local_308 = 1;
  uVar12 = FUN_1401694cc(&DAT_140406500);
  FUN_14016c8bc(uVar12,0xffff,&PTR_s_CMFCToolTipCtrl_1402ffcd0);
  FUN_14014379c(&PTR_s_MargreteVisualManagerDarkMode_140397b10);
  local_388 = (LPCWSTR ******)0x0;
  uStack_380 = 0;
  local_378 = 0;
  local_370 = 0;
  FUN_140003b50(&local_388,L"slide",5);
  FUN_140095950(param_1 + 0x7f,&local_388);
  pCVar17 = (CSingleDocTemplate *)FUN_1400f3188(0xf8);
  local_360 = pCVar17;
  if (pCVar17 == (CSingleDocTemplate *)0x0) {
    pCVar17 = (CSingleDocTemplate *)0x0;
  }
  else {
    FUN_1402d2e00(pCVar17,0,0xf8);
    CSingleDocTemplate::CSingleDocTemplate
              (pCVar17,0x80,(CRuntimeClass *)&PTR_s_CMargreteDoc_140393370,
               (CRuntimeClass *)&PTR_s_CMainFrame_140396610,
               (CRuntimeClass *)&PTR_s_CMargreteView_140393b70);
    *(undefined ***)pCVar17 = CMgxcDocTemplate::vftable;
    *(undefined8 *)(pCVar17 + 0xf0) = 0;
  }
  param_1[0x7c] = (longlong)pCVar17;
  if (pCVar17 == (CSingleDocTemplate *)0x0) {
    return 0;
  }
  FUN_140160bb8(param_1,pCVar17);
  local_2e8 = (undefined **)0x0;
  uStack_2e0 = 0;
  local_2d8 = 0;
  uStack_2d0 = 0;
  local_2c8 = 0;
  uStack_2c0 = 0;
  local_2b8 = 0;
  uStack_2b0 = 0;
  local_2a8 = 0;
  pwStack_2a0 = (wchar_t *)0x0;
  local_298 = (wchar_t *)0x0;
  uStack_290 = 0;
  local_288 = 0;
  FUN_140166be8(&local_2e8);
  local_2e8 = CMargreteCommandLineInfo::vftable;
  pwStack_2a0 = L"windowPosLeft=";
  local_298 = L"windowPosTop=";
  uStack_290 = (uStack_290 >> 8 & 0xffffff) << 8;
  local_288 = (local_288 >> 8 & 0xffffff) << 8;
  FUN_140167aac(param_1,&local_2e8);
  iVar6 = FUN_1400bff10(param_1,&local_2e8);
  if (iVar6 != 0) {
    if (((char)local_288 != '\0') && ((char)uStack_290 != '\0')) {
      FUN_1400fedf0(param_1[8],0,local_288._4_4_);
    }
    DragAcceptFiles(*(HWND *)(param_1[8] + 0x40),1);
    local_388 = (LPCWSTR ******)0x0;
    uStack_380 = 0;
    local_378 = 0;
    local_370 = 0;
    FUN_140003b50(&local_388,L"data\\tap.wav",0xc);
    puVar16 = (undefined8 *)FUN_14000ce10(&local_350,&DAT_140406880,&local_388);
    if (7 < (ulonglong)puVar16[3]) {
      puVar16 = (undefined8 *)*puVar16;
    }
    uVar9 = BASS_StreamCreateFile(0,puVar16,0);
    *(undefined4 *)(param_1 + 0x5b) = uVar9;
    FUN_140002a40(&local_350);
    FUN_140002a40(&local_388);
    local_388 = (LPCWSTR ******)0x0;
    uStack_380 = 0;
    local_378 = 0;
    local_370 = 0;
    FUN_140003b50(&local_388,L"data\\met2.wav",0xd);
    puVar16 = (undefined8 *)FUN_14000ce10(&local_350,&DAT_140406880);
    if (7 < (ulonglong)puVar16[3]) {
      puVar16 = (undefined8 *)*puVar16;
    }
    uVar9 = BASS_StreamCreateFile(0,puVar16);
    *(undefined4 *)((longlong)param_1 + 0x2dc) = uVar9;
    FUN_140002a40(&local_350);
    FUN_140002a40(&local_388);
    FUN_14000b250(param_1 + 0x5b);
    lVar11 = FUN_1401297ac();
    LoadMenuW(*(HINSTANCE *)(lVar11 + 0x18),(LPCWSTR)0x1fd);
    Attach(param_1 + 0x7d);
    bVar3 = false;
    local_368 = (LPWSTR)FUN_140129828();
    plVar1 = param_1 + 0x84;
    do {
      pWVar10 = local_368;
      if (bVar21) {
        do {
          BVar5 = PeekMessageW((LPMSG)(pWVar10 + 0x2c),(HWND)0x0,0,0,0);
          if (BVar5 != 0) break;
          iVar6 = (**(code **)(*param_1 + 0xc0))(param_1);
          bVar23 = false;
          if (iVar6 != 0) {
            bVar23 = bVar21;
          }
          bVar21 = bVar23;
          bVar23 = bVar21;
        } while (bVar21);
      }
      pWVar10 = local_368;
      iVar6 = (**(code **)(*param_1 + 0xb8))(param_1);
      while (iVar6 != 0) {
        iVar6 = (**(code **)(*param_1 + 200))(param_1);
        if (iVar6 != 0) {
          bVar23 = true;
        }
        BVar5 = PeekMessageW((LPMSG)(pWVar10 + 0x2c),(HWND)0x0,0,0,0);
        bVar21 = bVar23;
        if (BVar5 == 0) goto LAB_1400bde86;
        iVar6 = (**(code **)(*param_1 + 0xb8))(param_1);
      }
      bVar3 = true;
LAB_1400bde86:
      iVar6 = FUN_1400f21a0(plVar1);
      if (iVar6 != 0) {
                    /* WARNING: Subroutine does not return */
        FUN_1400f241c(5);
      }
      if (*(int *)((longlong)param_1 + 0x46c) == 0x7fffffff) {
        *(undefined4 *)((longlong)param_1 + 0x46c) = 0x7ffffffe;
                    /* WARNING: Subroutine does not return */
        FUN_1400f241c(6);
      }
      if (param_1[0x8f] == 0) {
        FUN_1400f21a8(plVar1);
      }
      else {
        lVar11 = *(longlong *)param_1[0x8e];
        if ((undefined8 *)(lVar11 + 0x10) == (undefined8 *)0x0) {
          local_350.hwnd = (HWND)0x0;
          local_350.message = 0;
          local_350._12_4_ = 0;
          local_350.wParam = 0;
          local_350.lParam = 0;
          local_350.time = 0;
          local_350.pt.x = 0;
          local_350.pt.y = 0;
          local_350._44_4_ = 0;
          puVar18 = __doserrno();
          *puVar18 = 0x16;
          FUN_1402a2d14();
        }
        else {
          local_350.hwnd = *(HWND *)(lVar11 + 0x10);
          local_350._8_8_ = *(undefined8 *)(lVar11 + 0x18);
          local_350.wParam = *(WPARAM *)(lVar11 + 0x20);
          local_350.lParam = *(LPARAM *)(lVar11 + 0x28);
          local_350._32_8_ = *(undefined8 *)(lVar11 + 0x30);
          local_350._40_8_ = *(undefined8 *)(lVar11 + 0x38);
        }
        plVar15 = *(longlong **)param_1[0x8e];
        lVar11 = *plVar15;
        param_1[0x8f] = param_1[0x8f] + -1;
        *(longlong *)plVar15[1] = lVar11;
        *(longlong *)(lVar11 + 8) = plVar15[1];
        FUN_140004c40();
        FUN_1400f21a8(plVar1);
        DispatchMessageW(&local_350);
      }
    } while (!bVar3);
    uVar22 = 1;
  }
  FUN_140166ed8(&local_2e8);
  return uVar22;
code_r0x0001400bd7af:
  plVar20 = (longlong *)*plVar20;
  if (plVar20 == plVar15) goto LAB_1400bd7ea;
  goto LAB_1400bd790;
}


=== uses 140393370 @ FUN_1400c3340 1400c3340

undefined ** FUN_1400c3340(void)

{
  return &PTR_s_CMargreteDoc_140393370;
}


