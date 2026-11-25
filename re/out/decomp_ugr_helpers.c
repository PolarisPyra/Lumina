=== FUN_1400341e0 1400341e0

longlong * FUN_1400341e0(longlong *param_1)

{
  undefined1 uVar1;
  longlong *plVar2;
  undefined8 *puVar3;
  undefined1 local_18 [8];
  longlong *local_10;
  
  local_10 = *(longlong **)
              (*(longlong *)((longlong)*(int *)(*param_1 + 4) + 0x40 + (longlong)param_1) + 8);
  (**(code **)(*local_10 + 8))();
  plVar2 = (longlong *)FUN_140039310(local_18);
  uVar1 = (**(code **)(*plVar2 + 0x40))(plVar2,10);
  if (local_10 != (longlong *)0x0) {
    puVar3 = (undefined8 *)(**(code **)(*local_10 + 0x10))();
    if (puVar3 != (undefined8 *)0x0) {
      (**(code **)*puVar3)(puVar3,1);
    }
  }
  FUN_1400358d0(param_1,uVar1);
  FUN_140033990(param_1);
  return param_1;
}


=== FUN_1400319e0 1400319e0

longlong * FUN_1400319e0(longlong *param_1,undefined8 param_2)

{
  int iVar1;
  char cVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  uint uVar6;
  char *pcVar7;
  uint uVar8;
  longlong lVar9;
  bool bVar10;
  uint local_78 [2];
  longlong *plStack_70;
  char local_68 [16];
  undefined1 local_58 [64];
  
  uVar8 = 0;
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 8))();
  }
  lVar9 = *param_1;
  if (*(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0) {
    plVar3 = *(longlong **)((longlong)*(int *)(lVar9 + 4) + 0x50 + (longlong)param_1);
    if ((plVar3 == (longlong *)0x0) || (plVar3 == param_1)) {
      bVar10 = true;
    }
    else {
      FUN_140033990(plVar3);
      lVar9 = *param_1;
      bVar10 = *(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0;
    }
  }
  else {
    bVar10 = false;
  }
  if (bVar10) {
    plStack_70 = *(longlong **)
                  (*(longlong *)((longlong)*(int *)(lVar9 + 4) + 0x40 + (longlong)param_1) + 8);
    (**(code **)(*plStack_70 + 8))();
    plVar3 = (longlong *)FUN_140034630(local_78);
    if ((plStack_70 != (longlong *)0x0) &&
       (puVar4 = (undefined8 *)(**(code **)(*plStack_70 + 0x10))(), puVar4 != (undefined8 *)0x0)) {
      (**(code **)*puVar4)(puVar4,1);
    }
    lVar9 = (longlong)*(int *)(*param_1 + 4) + (longlong)param_1;
    plStack_70 = *(longlong **)(lVar9 + 0x48);
    local_78[0] = local_78[0] & 0xffffff00;
    (**(code **)(*plVar3 + 0x28))
              (plVar3,local_68,local_78,lVar9,*(undefined1 *)(lVar9 + 0x58),param_2);
    uVar8 = 0;
    if (local_68[0] != '\0') {
      uVar8 = 4;
    }
  }
  iVar1 = *(int *)(*param_1 + 4);
  uVar6 = 4;
  if (*(longlong *)((longlong)param_1 + (longlong)iVar1 + 0x48) != 0) {
    uVar6 = 0;
  }
  uVar6 = uVar6 | uVar8 | *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) & 0x17;
  *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) = uVar6;
  uVar6 = uVar6 & *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x14);
  if (uVar6 != 0) {
    if ((uVar6 & 4) == 0) {
      pcVar7 = "ios_base::failbit set";
      if ((uVar6 & 2) == 0) {
        pcVar7 = "ios_base::eofbit set";
      }
    }
    else {
      pcVar7 = "ios_base::badbit set";
    }
    uVar5 = FUN_140038c40(local_68,1);
    FUN_140038a90(local_58,pcVar7,uVar5);
                    /* WARNING: Subroutine does not return */
    FUN_14029eaf4(local_58,&DAT_1403ea6f8);
  }
  cVar2 = __uncaught_exception();
  if (cVar2 == '\0') {
    FUN_140033af0(param_1);
  }
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 0x10))();
  }
  return param_1;
}


=== FUN_140031bf0 140031bf0

longlong * FUN_140031bf0(longlong *param_1,undefined4 param_2)

{
  int iVar1;
  char cVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  uint uVar6;
  char *pcVar7;
  uint uVar8;
  longlong lVar9;
  bool bVar10;
  uint local_78 [2];
  longlong *plStack_70;
  char local_68 [16];
  undefined1 local_58 [48];
  
  uVar8 = 0;
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 8))();
  }
  lVar9 = *param_1;
  if (*(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0) {
    plVar3 = *(longlong **)((longlong)*(int *)(lVar9 + 4) + 0x50 + (longlong)param_1);
    if ((plVar3 == (longlong *)0x0) || (plVar3 == param_1)) {
      bVar10 = true;
    }
    else {
      FUN_140033990(plVar3);
      lVar9 = *param_1;
      bVar10 = *(int *)((longlong)*(int *)(lVar9 + 4) + 0x10 + (longlong)param_1) == 0;
    }
  }
  else {
    bVar10 = false;
  }
  if (bVar10) {
    plStack_70 = *(longlong **)
                  (*(longlong *)((longlong)*(int *)(lVar9 + 4) + 0x40 + (longlong)param_1) + 8);
    (**(code **)(*plStack_70 + 8))();
    plVar3 = (longlong *)FUN_140034630(local_78);
    if ((plStack_70 != (longlong *)0x0) &&
       (puVar4 = (undefined8 *)(**(code **)(*plStack_70 + 0x10))(), puVar4 != (undefined8 *)0x0)) {
      (**(code **)*puVar4)(puVar4,1);
    }
    lVar9 = (longlong)*(int *)(*param_1 + 4) + (longlong)param_1;
    plStack_70 = *(longlong **)(lVar9 + 0x48);
    local_78[0] = local_78[0] & 0xffffff00;
    (**(code **)(*plVar3 + 0x48))
              (plVar3,local_68,local_78,lVar9,*(undefined1 *)(lVar9 + 0x58),param_2);
    uVar8 = 0;
    if (local_68[0] != '\0') {
      uVar8 = 4;
    }
  }
  iVar1 = *(int *)(*param_1 + 4);
  uVar6 = 4;
  if (*(longlong *)((longlong)param_1 + (longlong)iVar1 + 0x48) != 0) {
    uVar6 = 0;
  }
  uVar6 = uVar6 | uVar8 | *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) & 0x17;
  *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x10) = uVar6;
  uVar6 = uVar6 & *(uint *)((longlong)param_1 + (longlong)iVar1 + 0x14);
  if (uVar6 != 0) {
    if ((uVar6 & 4) == 0) {
      pcVar7 = "ios_base::failbit set";
      if ((uVar6 & 2) == 0) {
        pcVar7 = "ios_base::eofbit set";
      }
    }
    else {
      pcVar7 = "ios_base::badbit set";
    }
    uVar5 = FUN_140038c40(local_68,1);
    FUN_140038a90(local_58,pcVar7,uVar5);
                    /* WARNING: Subroutine does not return */
    FUN_14029eaf4(local_58,&DAT_1403ea6f8);
  }
  cVar2 = __uncaught_exception();
  if (cVar2 == '\0') {
    FUN_140033af0(param_1);
  }
  plVar3 = *(longlong **)((longlong)*(int *)(*param_1 + 4) + 0x48 + (longlong)param_1);
  if (plVar3 != (longlong *)0x0) {
    (**(code **)(*plVar3 + 0x10))();
  }
  return param_1;
}


=== FUN_14012c8b8 14012c8b8

void FUN_14012c8b8(longlong param_1,longlong param_2,uint param_3)

{
  ulonglong uVar1;
  undefined8 uVar2;
  ulong *puVar3;
  
  if (param_2 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140101110();
  }
  uVar1 = FUN_1402ae8a0(param_2,1,param_3,*(undefined8 *)(param_1 + 0x28));
  if (uVar1 != param_3) {
    uVar2 = FUN_140006000(param_1 + 0x18);
    puVar3 = __doserrno();
                    /* WARNING: Subroutine does not return */
    FUN_1401f9bac(1,*puVar3,uVar2);
  }
  return;
}


=== FUN_14012c3c8 14012c3c8

undefined8 FUN_14012c3c8(CFile *param_1,longlong param_2,uint param_3,longlong param_4)

{
  int iVar1;
  undefined4 uVar2;
  undefined8 uVar3;
  ulong *puVar4;
  uint uVar5;
  uint uVar6;
  longlong lVar7;
  char local_res10 [8];
  
  if (param_2 == 0) {
    return 0;
  }
  *(undefined8 *)(param_1 + 0x28) = 0;
  iVar1 = FUN_1401fafc8(param_1,param_2,param_3 & 0xffffbfff);
  if (iVar1 == 0) {
    return 0;
  }
  if ((param_3 >> 0xc & 1) == 0) {
    local_res10[0] = 'a';
    if ((param_3 & 1) == 0) {
      local_res10[0] = 'r';
    }
  }
  else {
    local_res10[0] = (-((param_3 & 0x2000) != 0) & 0xeaU) + 0x77;
  }
  lVar7 = 1;
  if (local_res10[0] == 'r') {
    if ((param_3 & 2) == 0) goto LAB_14012c454;
  }
  else if ((param_3 & 1) != 0) goto LAB_14012c454;
  local_res10[1] = 0x2b;
  lVar7 = 2;
LAB_14012c454:
  uVar5 = param_3 & 0x8000;
  uVar6 = ~-(uint)(uVar5 != 0) & 0x4000;
  local_res10[lVar7] = (-(uVar5 != 0) & 0xeeU) + 0x74;
  if (3 < lVar7 + 1U) {
                    /* WARNING: Subroutine does not return */
    FUN_14029c944(lVar7 + 1U,-uVar5);
  }
  local_res10[lVar7 + 1] = '\0';
  if ((param_3 >> 10 & 1) != 0) {
    uVar6 = uVar6 ^ 0x4000 | 0x10000;
  }
  iVar1 = FUN_1402b71a8(*(undefined8 *)(param_1 + 8),uVar6);
  if (iVar1 != -1) {
    uVar3 = thunk_FUN_1402b6448(iVar1,local_res10);
    *(undefined8 *)(param_1 + 0x28) = uVar3;
  }
  if (*(longlong *)(param_1 + 0x28) != 0) {
    return 1;
  }
  if (param_4 != 0) {
    puVar4 = __doserrno();
    *(ulong *)(param_4 + 0x14) = *puVar4;
    puVar4 = __doserrno();
    uVar2 = FUN_1401f9d74(*puVar4);
    *(undefined4 *)(param_4 + 0x10) = uVar2;
  }
  CFile::Abort(param_1);
  return 0;
}


=== FUN_1400038d0 1400038d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

uint * FUN_1400038d0(uint *param_1,LPCWSTR param_2)

{
  int cbMultiByte;
  uint *lpMultiByteStr;
  LPCWSTR pWVar1;
  undefined1 auStackY_98 [32];
  uint local_48;
  uint uStack_44;
  uint uStack_40;
  uint uStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStackY_98;
  if (*(longlong *)(param_2 + 8) == 0) {
    param_1[0] = 0;
    param_1[1] = 0;
    param_1[2] = 0;
    param_1[3] = 0;
    param_1[4] = 0;
    param_1[5] = 0;
    param_1[6] = 0;
    param_1[7] = 0;
    FUN_140003d30(0,&DAT_140347969,0);
  }
  else {
    pWVar1 = param_2;
    if (7 < *(ulonglong *)(param_2 + 0xc)) {
      pWVar1 = *(LPCWSTR *)param_2;
    }
    cbMultiByte = WideCharToMultiByte(0xfde9,0,pWVar1,(int)*(longlong *)(param_2 + 8),(LPSTR)0x0,0,
                                      (LPCSTR)0x0,(LPBOOL)0x0);
    FUN_140003c20(&local_48,(longlong)cbMultiByte,0);
    lpMultiByteStr = &local_48;
    if (0xf < uStack_30) {
      lpMultiByteStr = (uint *)CONCAT44(uStack_44,local_48);
    }
    pWVar1 = param_2;
    if (7 < *(ulonglong *)(param_2 + 0xc)) {
      pWVar1 = *(LPCWSTR *)param_2;
    }
    WideCharToMultiByte(0xfde9,0,pWVar1,*(int *)(param_2 + 8),(LPSTR)lpMultiByteStr,cbMultiByte,
                        (LPCSTR)0x0,(LPBOOL)0x0);
    *param_1 = local_48;
    param_1[1] = uStack_44;
    param_1[2] = uStack_40;
    param_1[3] = uStack_3c;
    param_1[4] = (uint)local_38;
    param_1[5] = local_38._4_4_;
    param_1[6] = (uint)uStack_30;
    param_1[7] = uStack_30._4_4_;
    local_38 = 0;
    uStack_30 = 0xf;
    local_48 = local_48 & 0xffffff00;
    FUN_140003430(&local_48);
  }
  FUN_140002a40(param_2);
  return param_1;
}


=== FUN_14002e5d0 14002e5d0

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14002e5d0(longlong param_1)

{
  undefined4 *puVar1;
  int iVar2;
  undefined8 *puVar3;
  longlong local_res8;
  undefined4 local_88;
  undefined4 uStack_84;
  undefined4 uStack_80;
  undefined4 uStack_7c;
  undefined4 uStack_78;
  undefined4 uStack_74;
  undefined8 local_70;
  undefined8 uStack_68;
  undefined8 uStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 local_48;
  ulonglong auStack_40 [4];
  ulonglong uStack_20;
  
  FUN_1400fee54(param_1 + 0x1a8,L"My Course");
  SendMessageW(*(HWND *)(param_1 + 0x2d0),0x14e,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1378),0x471,0,10);
  SendMessageW(*(HWND *)(param_1 + 0x1468),0x471,0,1);
  SendMessageW(*(HWND *)(param_1 + 0xee0),0x14e,0,0);
  SendMessageW(*(HWND *)(param_1 + 0xfd0),0x14e,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1558),0x471,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1648),0x471,0,0);
  puVar3 = (undefined8 *)(param_1 + 0x678);
  iVar2 = 0;
  do {
    auStack_40[0] = 0;
    uStack_50 = 0;
    uStack_84 = 0;
    local_48 = 0;
    local_88 = 0;
    local_70 = 0;
    uStack_80 = 0;
    uStack_7c = 0;
    uStack_78 = 0;
    uStack_74 = 0;
    uStack_68 = 0;
    uStack_60 = 0;
    uStack_58 = 0;
    FUN_140003b50(&uStack_80,&DAT_14034796c,0);
    uStack_58 = 0;
    uStack_50 = 0;
    local_48 = 7;
    uStack_60 = 0;
    auStack_40[0] = auStack_40[0] & 0xffffffffffffff00;
    local_res8 = (longlong)iVar2 * 0x50 + 0x17e8 + param_1;
    FUN_140036810(1,&local_res8);
    if ((char)auStack_40[0] != -1) {
      if ((char)auStack_40[0] == '\0') {
        FUN_140002a40(&uStack_60);
        puVar1 = &uStack_80;
      }
      else {
        puVar1 = &local_88;
        if ((char)auStack_40[0] != '\x01') {
          FUN_1400330d0();
          goto LAB_14002e779;
        }
      }
      FUN_140002a40(puVar1);
    }
LAB_14002e779:
    SendMessageW((HWND)*puVar3,0x14e,0,0);
    iVar2 = iVar2 + 1;
    puVar3 = puVar3 + 0x1e;
    if (2 < iVar2) {
      uStack_74 = 0;
      uStack_78 = 0;
      local_48 = 0;
      local_88 = 0;
      uStack_84 = 0;
      auStack_40[2] = 0;
      uStack_20 = 0;
      auStack_40[3] = 0;
      uStack_80 = (undefined4)DAT_140398678;
      uStack_7c = (undefined4)((ulonglong)DAT_140398678 >> 0x20);
      uStack_68 = _DAT_140398960;
      uStack_60 = _UNK_140398968;
      local_70 = 0;
      auStack_40[0] = 0;
      auStack_40[1] = 0;
      uStack_58 = _DAT_140398940;
      uStack_50 = _UNK_140398948;
      FUN_140003b50(auStack_40,L"None",4);
      *(undefined1 *)(param_1 + 0x18d8) = (undefined1)local_88;
      *(ulonglong *)(param_1 + 0x18e0) = CONCAT44(uStack_7c,uStack_80);
      *(undefined1 *)(param_1 + 0x18e8) = (undefined1)uStack_78;
      *(undefined8 *)(param_1 + 0x18f0) = local_70;
      *(undefined8 *)(param_1 + 0x18f8) = uStack_68;
      uStack_20 = uStack_20 & 0xffffffffffffff00;
      *(undefined8 *)(param_1 + 0x1910) = uStack_50;
      *(undefined8 *)(param_1 + 0x1900) = uStack_60;
      *(undefined8 *)(param_1 + 0x1908) = uStack_58;
      *(undefined1 *)(param_1 + 0x1918) = (undefined1)local_48;
      FUN_140003010(param_1 + 0x1920,auStack_40);
      *(undefined1 *)(param_1 + 0x1940) = (undefined1)uStack_20;
      FUN_140002a40(auStack_40);
      FUN_14002e8b0(param_1);
      return;
    }
  } while( true );
}


