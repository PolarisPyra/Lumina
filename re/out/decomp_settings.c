=== ConfVersion @ FUN_1400bf290 1400bf290

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400bf290(longlong param_1)

{
  int *piVar1;
  wchar_t *pwVar2;
  wchar_t *pwVar3;
  undefined8 *puVar4;
  undefined4 uVar5;
  int iVar6;
  longlong *plVar7;
  ulong *puVar8;
  size_t sVar9;
  size_t sVar10;
  longlong lVar11;
  ulonglong uVar12;
  ulonglong uVar13;
  ulonglong uVar14;
  undefined8 *puVar15;
  int iVar16;
  longlong lVar17;
  longlong lVar18;
  undefined1 auStack_d8 [32];
  undefined8 *local_b8;
  longlong local_a8;
  ulonglong *local_a0;
  ulonglong local_98;
  ulonglong uStack_90;
  longlong local_88;
  wchar_t *local_80;
  undefined8 local_78;
  undefined8 *local_70;
  undefined8 *puStack_68;
  undefined8 *local_60;
  ulonglong local_58;
  ulonglong uStack_50;
  ulonglong *local_48;
  undefined8 local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  uVar14 = 0;
  uVar5 = FUN_140169258(param_1,L"Settings",L"ConfVersion",0);
  *(undefined4 *)(param_1 + 0x1e8) = uVar5;
  iVar6 = FUN_140169258(param_1,L"Settings",L"LockToolbars",0);
  *(bool *)(param_1 + 0x1dd) = iVar6 != 0;
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlaybackRate",0);
  *(undefined4 *)(param_1 + 0x1e0) = uVar5;
  uVar5 = FUN_140169258(param_1,L"Settings",L"MRUFiles",10);
  *(undefined4 *)(param_1 + 0x1ec) = uVar5;
  iVar6 = FUN_140169258(param_1,L"Settings",L"PrettyUgc",0);
  *(bool *)(param_1 + 0x1f0) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"EnableAntialias",1);
  *(bool *)(param_1 + 0x1f1) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"GhostNote",0);
  *(bool *)(param_1 + 0x202) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"ForceFixedJudgment",1);
  *(bool *)(param_1 + 0x203) = iVar6 != 0;
  uVar5 = FUN_140169258(param_1,L"Settings",L"ConvertNextChart",0);
  *(undefined4 *)(param_1 + 0x204) = uVar5;
  local_b8 = (undefined8 *)&DAT_14034796c;
  plVar7 = (longlong *)FUN_140169348(param_1,&local_a8,L"Settings",L"DefaultNotesDesigner");
  lVar17 = -1;
  do {
    lVar17 = lVar17 + 1;
  } while (*(short *)(*plVar7 + lVar17 * 2) != 0);
  FUN_14000cf80(param_1 + 0x208);
  LOCK();
  piVar1 = (int *)(local_a8 + -8);
  iVar6 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar6 < 2) {
    (**(code **)(**(longlong **)(local_a8 + -0x18) + 8))();
  }
  local_b8 = (undefined8 *)&DAT_14034796c;
  plVar7 = (longlong *)FUN_140169348(param_1,&local_a8,L"Settings",L"UmiguriAppDir");
  lVar17 = -1;
  do {
    lVar17 = lVar17 + 1;
  } while (*(short *)(*plVar7 + lVar17 * 2) != 0);
  local_58 = 0;
  uStack_50 = 0;
  local_48 = (ulonglong *)0x0;
  local_40 = 0;
  FUN_140003b50(&local_58);
  FUN_140003010(param_1 + 0x228,&local_58);
  FUN_140002a40(&local_58);
  LOCK();
  piVar1 = (int *)(local_a8 + -8);
  iVar6 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar6 < 2) {
    (**(code **)(**(longlong **)(local_a8 + -0x18) + 8))();
  }
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlayVolumeBGM",10);
  *(undefined4 *)(param_1 + 500) = uVar5;
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlayVolumeNote",10);
  *(undefined4 *)(param_1 + 0x1f8) = uVar5;
  uVar5 = FUN_140169258(param_1,L"Settings",L"PlayVolumeMet",10);
  *(undefined4 *)(param_1 + 0x1fc) = uVar5;
  iVar6 = FUN_140169258(param_1,L"Settings",L"PlayHighPerformance",1);
  *(bool *)(param_1 + 0x200) = iVar6 != 0;
  iVar6 = FUN_140169258(param_1,L"Settings",L"PlayHighResTimer",0);
  *(bool *)(param_1 + 0x201) = iVar6 != 0;
  local_80 = (wchar_t *)0x0;
  local_78 = (ulonglong)local_78._4_4_ << 0x20;
  local_b8 = &local_78;
  FUN_140169118(param_1,L"Settings",L"LastProofreadItems",&local_80);
  plVar7 = (longlong *)(param_1 + 0x2b8);
  uVar13 = local_78 & 0xffffffff;
  lVar18 = *(longlong *)(param_1 + 0x2c0);
  lVar17 = *plVar7;
  uVar12 = lVar18 - lVar17;
  if (uVar13 < uVar12) {
    lVar17 = lVar17 + uVar13;
LAB_1400bf62c:
    *(longlong *)(param_1 + 0x2c0) = lVar17;
  }
  else if (uVar12 < uVar13) {
    if (uVar13 <= (ulonglong)(*(longlong *)(param_1 + 0x2c8) - lVar17)) {
      FUN_1402d2e00(lVar18,0,uVar13 - uVar12);
      lVar17 = lVar18 + (uVar13 - uVar12);
      goto LAB_1400bf62c;
    }
    FUN_1400c2430(plVar7,uVar13);
  }
  lVar17 = *plVar7;
  if ((*(longlong *)(param_1 + 0x2c0) - lVar17 == (local_78 & 0xffffffff)) &&
     ((local_78 & 0xffffffff) != 0)) {
    if (lVar17 != 0) {
      if (local_80 != (wchar_t *)0x0) {
        FUN_1402d2760(lVar17,local_80,local_78 & 0xffffffff);
        goto LAB_1400bf674;
      }
      FUN_1402d2e00();
    }
    puVar8 = __doserrno();
    *puVar8 = 0x16;
    FUN_1402a2d14();
  }
LAB_1400bf674:
  FUN_1402ad344(local_80);
  uVar5 = FUN_140169258(param_1,L"Settings",L"LastProofreadTemplateIndex",0);
  *(undefined4 *)(param_1 + 0x2d0) = uVar5;
  local_70 = (undefined8 *)0x0;
  puStack_68 = (undefined8 *)0x0;
  local_60 = (undefined8 *)0x0;
  local_80 = (wchar_t *)0x0;
  local_b8 = (undefined8 *)&DAT_14034796c;
  FUN_140169348(param_1,&local_80,L"Settings",L"Plugins");
  pwVar3 = local_80;
  local_78 = 0;
  pwVar2 = local_80 + *(int *)(local_80 + -8);
  if (local_80 < pwVar2) {
    sVar9 = wcsspn(local_80,L";");
    if (pwVar3 + (int)sVar9 < pwVar2) {
      sVar10 = wcscspn(pwVar3 + (int)sVar9,L";");
      iVar6 = (int)sVar10 + 1 + (int)sVar9;
      FUN_14009d190(&local_80,&local_78,sVar9 & 0xffffffff,sVar10 & 0xffffffff);
      goto LAB_1400bf776;
    }
  }
  iVar6 = -1;
  if ((*(longlong **)(local_80 + -0xc) == (longlong *)0x0) ||
     (plVar7 = (longlong *)(**(code **)(**(longlong **)(local_80 + -0xc) + 0x20))(),
     plVar7 == (longlong *)0x0)) {
    plVar7 = (longlong *)FUN_140101490();
    plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
  }
  if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  lVar17 = (**(code **)(*plVar7 + 0x18))();
  local_78 = lVar17 + 0x18;
LAB_1400bf776:
  iVar16 = *(int *)(local_78 + -0x10);
  lVar17 = local_78;
  do {
    if (iVar16 == 0) {
      local_98 = 0;
      uStack_90 = 0;
      local_88 = 0;
      uVar12 = (longlong)puStack_68 - (longlong)local_70 >> 5;
      if (uVar12 != 0) {
        if (0x7ffffffffffffff < uVar12) {
                    /* WARNING: Subroutine does not return */
          FUN_1400092c0();
        }
        uVar12 = uVar12 * 0x20;
        if (uVar12 != 0) {
          if (uVar12 < 0x1000) {
            uVar14 = FUN_1400f3188(uVar12);
          }
          else {
            if (uVar12 + 0x27 <= uVar12) {
                    /* WARNING: Subroutine does not return */
              FUN_140002740();
            }
            lVar18 = FUN_1400f3188();
            if (lVar18 == 0) {
                    /* WARNING: Subroutine does not return */
              FUN_1402a2d34();
            }
            uVar14 = lVar18 + 0x27U & 0xffffffffffffffe0;
            *(longlong *)(uVar14 - 8) = lVar18;
          }
        }
        puVar4 = puStack_68;
        local_88 = uVar12 + uVar14;
        local_a0 = &local_98;
        local_48 = &local_98;
        local_98 = uVar14;
        uStack_90 = uVar14;
        local_58 = uVar14;
        for (puVar15 = local_70; uStack_50 = uVar14, puVar15 != puVar4; puVar15 = puVar15 + 4) {
          FUN_1400034a0(uVar14,puVar15);
          uVar14 = uVar14 + 0x20;
        }
        uStack_90 = uVar14;
      }
      FUN_1400ed840(param_1 + 0x408,&local_98);
      LOCK();
      piVar1 = (int *)(lVar17 + -8);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 < 2) {
        (**(code **)(**(longlong **)(lVar17 + -0x18) + 8))();
      }
      LOCK();
      pwVar2 = local_80 + -4;
      iVar6 = *(int *)pwVar2;
      *(int *)pwVar2 = *(int *)pwVar2 + -1;
      UNLOCK();
      if (iVar6 < 2) {
        (**(code **)(**(longlong **)(local_80 + -0xc) + 8))();
      }
      FUN_14002b460(&local_70);
      *(undefined4 *)(param_1 + 0x248) = *(undefined4 *)(param_1 + 0x1e8);
      *(undefined4 *)(param_1 + 0x24c) = *(undefined4 *)(param_1 + 0x1ec);
      *(undefined1 *)(param_1 + 0x250) = *(undefined1 *)(param_1 + 0x1f0);
      *(undefined1 *)(param_1 + 0x251) = *(undefined1 *)(param_1 + 0x1f1);
      *(undefined4 *)(param_1 + 0x254) = *(undefined4 *)(param_1 + 500);
      *(undefined4 *)(param_1 + 600) = *(undefined4 *)(param_1 + 0x1f8);
      *(undefined4 *)(param_1 + 0x25c) = *(undefined4 *)(param_1 + 0x1fc);
      *(undefined1 *)(param_1 + 0x260) = *(undefined1 *)(param_1 + 0x200);
      *(undefined1 *)(param_1 + 0x261) = *(undefined1 *)(param_1 + 0x201);
      *(undefined1 *)(param_1 + 0x262) = *(undefined1 *)(param_1 + 0x202);
      *(undefined1 *)(param_1 + 0x263) = *(undefined1 *)(param_1 + 0x203);
      *(undefined4 *)(param_1 + 0x264) = *(undefined4 *)(param_1 + 0x204);
      plVar7 = (longlong *)(param_1 + 0x208);
      if ((longlong *)(param_1 + 0x268) != plVar7) {
        if (7 < *(ulonglong *)(param_1 + 0x220)) {
          plVar7 = (longlong *)*plVar7;
        }
        FUN_14000cf80((longlong *)(param_1 + 0x268),plVar7,*(undefined8 *)(param_1 + 0x218));
      }
      plVar7 = (longlong *)(param_1 + 0x228);
      if ((longlong *)(param_1 + 0x288) != plVar7) {
        if (7 < *(ulonglong *)(param_1 + 0x240)) {
          plVar7 = (longlong *)*plVar7;
        }
        FUN_14000cf80((longlong *)(param_1 + 0x288),plVar7,*(undefined8 *)(param_1 + 0x238));
      }
      return;
    }
    if (puStack_68 == local_60) {
      FUN_1400c25d0(&local_70,puStack_68,&local_78);
      lVar17 = local_78;
    }
    else {
      *puStack_68 = 0;
      puStack_68[1] = 0;
      puStack_68[2] = 0;
      puStack_68[3] = 0;
      lVar18 = -1;
      do {
        lVar18 = lVar18 + 1;
      } while (*(short *)(lVar17 + lVar18 * 2) != 0);
      FUN_140003b50(puStack_68,lVar17);
      puStack_68 = puStack_68 + 4;
    }
    if (iVar6 < 0) {
                    /* WARNING: Subroutine does not return */
      FUN_140005e10(0x80070057);
    }
    pwVar2 = local_80 + iVar6;
    pwVar3 = local_80 + *(int *)(local_80 + -8);
    if (pwVar2 < pwVar3) {
      local_a0 = (ulonglong *)wcsspn(pwVar2,L";");
      if (pwVar3 <= pwVar2 + (int)local_a0) goto LAB_1400bf845;
      sVar9 = wcscspn(pwVar2 + (int)local_a0,L";");
      iVar16 = (int)local_a0 + iVar6;
      iVar6 = iVar16 + 1 + (int)sVar9;
      FUN_14009d190(&local_80,&local_a8,iVar16,sVar9 & 0xffffffff);
    }
    else {
LAB_1400bf845:
      iVar6 = -1;
      if ((*(longlong **)(local_80 + -0xc) == (longlong *)0x0) ||
         (plVar7 = (longlong *)(**(code **)(**(longlong **)(local_80 + -0xc) + 0x20))(),
         plVar7 == (longlong *)0x0)) {
        plVar7 = (longlong *)FUN_140101490();
        plVar7 = (longlong *)(**(code **)(*plVar7 + 0x20))(plVar7);
      }
      if (plVar7 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_a8 = (**(code **)(*plVar7 + 0x18))(plVar7);
      local_a8 = local_a8 + 0x18;
    }
    lVar18 = local_a8;
    plVar7 = (longlong *)(lVar17 + -0x18);
    if ((longlong *)(local_a8 + -0x18) != plVar7) {
      if ((*(int *)(lVar17 + -8) < 0) || (*(longlong *)(local_a8 + -0x18) != *plVar7)) {
        FUN_140005a10(&local_78,local_a8,*(undefined4 *)(local_a8 + -0x10));
        lVar17 = local_78;
      }
      else {
        lVar11 = FUN_140008cf0();
        LOCK();
        piVar1 = (int *)(lVar17 + -8);
        iVar16 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar16 < 2) {
          (**(code **)(*(longlong *)*plVar7 + 8))((longlong *)*plVar7,plVar7);
        }
        local_78 = lVar11 + 0x18;
        lVar17 = local_78;
      }
    }
    LOCK();
    piVar1 = (int *)(lVar18 + -8);
    iVar16 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar16 < 2) {
      (**(code **)(**(longlong **)(lVar18 + -0x18) + 8))();
    }
    iVar16 = *(int *)(lVar17 + -0x10);
  } while( true );
}


=== ConfVersion @ FUN_1400be0b0 1400be0b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400be0b0(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  uint uVar2;
  undefined8 *puVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 *puVar6;
  ulonglong uVar7;
  int iVar8;
  undefined8 *puVar9;
  undefined8 ***pppuVar10;
  ulonglong *puVar11;
  undefined1 auStack_a8 [32];
  int local_88;
  undefined8 local_78;
  undefined8 ***local_70 [3];
  ulonglong local_58;
  ulonglong local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  local_78 = param_3;
  FUN_14016a620(param_1,L"Settings",L"ConfVersion",1);
  FUN_14016a620(param_1,L"Settings",L"LockToolbars",*(undefined1 *)(param_1 + 0x1dd));
  FUN_14016a620(param_1,L"Settings",L"PlaybackRate",*(undefined4 *)(param_1 + 0x1e0));
  FUN_14016a620(param_1,L"Settings",L"MRUFiles",*(undefined4 *)(param_1 + 0x1ec));
  FUN_14016a620(param_1,L"Settings",L"PrettyUgc",*(undefined1 *)(param_1 + 0x1f0));
  FUN_14016a620(param_1,L"Settings",L"EnableAntialias",*(undefined1 *)(param_1 + 0x1f1));
  FUN_14016a620(param_1,L"Settings",L"GhostNote",*(undefined1 *)(param_1 + 0x202));
  FUN_14016a620(param_1,L"Settings",L"ForceFixedJudgment",*(undefined1 *)(param_1 + 0x203));
  FUN_14016a620(param_1,L"Settings",L"ConvertNextChart",*(undefined4 *)(param_1 + 0x204));
  plVar4 = (longlong *)(param_1 + 0x208);
  if (7 < *(ulonglong *)(param_1 + 0x220)) {
    plVar4 = (longlong *)*plVar4;
  }
  FUN_14016a748(param_1,L"Settings",L"DefaultNotesDesigner",plVar4);
  FUN_1400034a0(local_70,param_1 + 0x228);
  pppuVar10 = local_70;
  if (7 < local_58) {
    pppuVar10 = local_70[0];
  }
  FUN_14016a748(param_1,L"Settings",L"UmiguriAppDir",pppuVar10);
  FUN_140002a40(local_70);
  FUN_14016a620(param_1,L"Settings",L"PlayVolumeBGM",*(undefined4 *)(param_1 + 500));
  FUN_14016a620(param_1,L"Settings",L"PlayVolumeNote",*(undefined4 *)(param_1 + 0x1f8));
  FUN_14016a620(param_1,L"Settings",L"PlayVolumeMet",*(undefined4 *)(param_1 + 0x1fc));
  FUN_14016a620(param_1,L"Settings",L"PlayHighPerformance",*(undefined1 *)(param_1 + 0x200));
  FUN_14016a620(param_1,L"Settings",L"PlayHighResTimer",*(undefined1 *)(param_1 + 0x201));
  puVar11 = *(ulonglong **)(param_1 + 0x2b8);
  if (puVar11 == *(ulonglong **)(param_1 + 0x2c0)) {
    local_50 = local_50 & 0xffffffff00000000;
    local_88 = 0;
    puVar11 = &local_50;
  }
  else {
    local_88 = (int)*(ulonglong **)(param_1 + 0x2c0) - (int)puVar11;
  }
  FUN_14016a4ec(param_1,L"Settings",L"LastProofreadItems",puVar11);
  FUN_14016a620(param_1,L"Settings",L"LastProofreadTemplateIndex",*(undefined4 *)(param_1 + 0x2d0));
  plVar4 = (longlong *)FUN_140101490();
  if (plVar4 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  lVar5 = (**(code **)(*plVar4 + 0x18))(plVar4);
  uVar7 = lVar5 + 0x18;
  puVar9 = *(undefined8 **)(param_1 + 0x408);
  puVar3 = *(undefined8 **)(param_1 + 0x410);
  local_50 = uVar7;
  if (puVar9 != puVar3) {
    do {
      if (*(char *)(puVar9 + 0x10) != '\0') {
        puVar6 = puVar9;
        if (7 < (ulonglong)puVar9[3]) {
          puVar6 = (undefined8 *)*puVar9;
        }
        if (puVar6 == (undefined8 *)0x0) {
          lVar5 = 0;
        }
        else {
          lVar5 = -1;
          do {
            lVar5 = lVar5 + 1;
          } while (*(short *)((longlong)puVar6 + lVar5 * 2) != 0);
        }
        FUN_1400c2e00(&local_50,puVar6,lVar5);
        uVar2 = *(uint *)(local_50 - 0x10);
        iVar8 = uVar2 + 1;
        if (iVar8 < 0) {
LAB_1400be490:
                    /* WARNING: Subroutine does not return */
          FUN_140005e10(0x80070057);
        }
        if ((int)(*(int *)(local_50 - 0xc) - iVar8 | 1U - *(int *)(local_50 - 8)) < 0) {
          FUN_140005da0(&local_50,iVar8);
        }
        *(undefined2 *)(local_50 + (ulonglong)uVar2 * 2) = 0x3b;
        if (*(int *)(local_50 - 0xc) < iVar8) goto LAB_1400be490;
        *(int *)(local_50 - 0x10) = iVar8;
        *(undefined2 *)(local_50 + (longlong)iVar8 * 2) = 0;
        uVar7 = local_50;
      }
      puVar9 = puVar9 + 0x16;
    } while (puVar9 != puVar3);
    param_3 = local_78;
  }
  FUN_14016a748(param_1,L"Settings",L"Plugins",uVar7);
  LOCK();
  piVar1 = (int *)(uVar7 - 8);
  iVar8 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar8 < 2) {
    (**(code **)(**(longlong **)(uVar7 - 0x18) + 8))();
  }
  FUN_14016a014(param_1,param_2,param_3);
  return;
}


=== Recent File List @ FUN_140167924 140167924

void FUN_140167924(longlong param_1,int param_2)

{
  undefined4 uVar1;
  longlong lVar2;
  undefined8 uVar3;
  
  uVar3 = 0;
  if ((param_2 != 0) && ((*(byte *)(param_1 + 0x148) & 0x20) == 0)) {
    lVar2 = FUN_1400f3188(0x38);
    if (lVar2 != 0) {
      uVar3 = FUN_140230150(lVar2,0,L"Recent File List",L"File%d",param_2,0x1e);
    }
    *(undefined8 *)(param_1 + 0x118) = uVar3;
    (*(code *)PTR__guard_dispatch_icall_1402e8838)(uVar3);
  }
  uVar1 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1,L"Settings",L"PreviewPages",0);
  *(undefined4 *)(param_1 + 0x134) = uVar1;
  return;
}


=== Settings @ FUN_1401686fc 1401686fc

void FUN_1401686fc(longlong param_1)

{
  if (*(longlong *)(param_1 + 0x118) != 0) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)();
  }
  if (*(int *)(param_1 + 0x134) != 0) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1,L"Settings",L"PreviewPages");
  }
  return;
}


=== Settings @ FUN_14025fe10 14025fe10

undefined4 FUN_14025fe10(undefined8 param_1,undefined8 param_2,int param_3,int param_4)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 in_stack_fffffffffffffeb8;
  longlong local_138;
  longlong local_130;
  longlong local_128 [4];
  CMemFile local_108 [96];
  undefined1 local_a8 [112];
  
  uVar2 = (undefined4)((ulonglong)in_stack_fffffffffffffeb8 >> 0x20);
  FUN_1401b2784(&local_130,L"MFCTasksPanes",param_2);
  if (param_3 == -1) {
    param_3 = FUN_1400fe844(param_1);
  }
  lVar4 = FUN_140101490();
  if (lVar4 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_138 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar4);
  local_138 = local_138 + 0x18;
  if (param_4 == -1) {
    FUN_140005fd0(&local_138,L"%TsMFCTasksPane-%d",local_130,param_3);
  }
  else {
    FUN_140005fd0(&local_138,L"%TsMFCTasksPane-%d%x",local_130,param_3,CONCAT44(uVar2,param_4));
  }
  CMemFile::CMemFile(local_108,0x400);
  FUN_1401445dc(local_a8,local_108,0,0x1000,0);
  (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1,local_a8);
  FUN_14014510c(local_a8);
  FUN_140144790(local_a8);
  uVar2 = FUN_1401aacf8(local_108);
  lVar4 = FUN_1401aabd0(local_108);
  if (lVar4 != 0) {
    local_128[0] = 0;
    local_128[1] = 0;
    uVar5 = FUN_1401af230(local_128,0,0);
    iVar3 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(uVar5,local_138);
    if (iVar3 != 0) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)(uVar5,L"Settings",lVar4,uVar2);
    }
    FUN_1402ad344(lVar4);
    if (local_128[0] != 0) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)(local_128[0],1);
    }
  }
  FUN_1401aaae8(local_108);
  uVar2 = thunk_FUN_140159020(param_1,param_2,param_3,param_4);
  LOCK();
  piVar1 = (int *)(local_138 + -8);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)();
  }
  LOCK();
  piVar1 = (int *)(local_130 + -8);
  iVar3 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar3 < 2) {
    (*(code *)PTR__guard_dispatch_icall_1402e8838)();
  }
  return uVar2;
}


=== Settings @ FUN_14025cc8c 14025cc8c

undefined4 FUN_14025cc8c(undefined8 param_1,undefined8 param_2,int param_3,int param_4)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 in_stack_fffffffffffffea8;
  longlong local_148;
  longlong local_140;
  undefined4 local_138 [2];
  longlong local_130;
  longlong local_128 [4];
  undefined1 local_108 [96];
  undefined1 local_a8 [112];
  
  uVar3 = (undefined4)((ulonglong)in_stack_fffffffffffffea8 >> 0x20);
  FUN_1401b2784(&local_140,L"MFCTasksPanes",param_2);
  if (param_3 == -1) {
    param_3 = FUN_1400fe844(param_1);
  }
  lVar4 = FUN_140101490();
  if (lVar4 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140005e10(0x80004005);
  }
  local_148 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(lVar4);
  local_148 = local_148 + 0x18;
  if (param_4 == -1) {
    FUN_140005fd0(&local_148,L"%TsMFCTasksPane-%d",local_140,param_3);
  }
  else {
    FUN_140005fd0(&local_148,L"%TsMFCTasksPane-%d%x",local_140,param_3,CONCAT44(uVar3,param_4));
  }
  local_130 = 0;
  local_128[0] = 0;
  local_128[1] = 0;
  uVar5 = FUN_1401af230(local_128,0,1);
  lVar4 = local_148;
  iVar2 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(uVar5,local_148);
  if ((iVar2 == 0) ||
     (iVar2 = (*(code *)PTR__guard_dispatch_icall_1402e8838)(uVar5,L"Settings",&local_130,local_138)
     , iVar2 == 0)) {
    if (local_128[0] != 0) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)(local_128[0],1);
    }
    LOCK();
    piVar1 = (int *)(lVar4 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 + -1 < 1) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)();
    }
    LOCK();
    piVar1 = (int *)(local_140 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 + -1 < 1) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)();
    }
    uVar3 = 0;
  }
  else {
    FUN_1401aaa6c(local_108,local_130,local_138[0],0);
    FUN_1401445dc(local_a8,local_108,1,0x1000,0);
    (*(code *)PTR__guard_dispatch_icall_1402e8838)(param_1,local_a8);
    FUN_140144790(local_a8);
    FUN_1401aaae8(local_108);
    if (local_130 != 0) {
      FUN_140004c40();
    }
    uVar3 = thunk_FUN_140157564(param_1,param_2,param_3,param_4);
    if (local_128[0] != 0) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)(local_128[0],1);
    }
    LOCK();
    piVar1 = (int *)(lVar4 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 + -1 < 1) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)();
    }
    LOCK();
    piVar1 = (int *)(local_140 + -8);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 + -1 < 1) {
      (*(code *)PTR__guard_dispatch_icall_1402e8838)();
    }
  }
  return uVar3;
}


