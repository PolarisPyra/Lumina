=== FUN_14000d380 14000d380

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14000d380(longlong param_1,longlong param_2)

{
  undefined8 uVar1;
  float fVar2;
  float fVar3;
  char cVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  undefined8 uVar7;
  longlong lVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  float fVar12;
  undefined1 auStack_118 [32];
  undefined4 local_f8;
  undefined8 local_e8;
  undefined8 uStack_e0;
  undefined8 *local_c8;
  undefined8 local_c0;
  undefined8 uStack_b8;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  int local_88;
  float local_80;
  float fStack_7c;
  float fStack_78;
  float fStack_74;
  undefined8 local_70;
  ulonglong local_68;
  
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_118;
  if (((*(longlong *)(param_1 + 8) != 0) && (*(longlong *)(param_1 + 0x20) != 0)) &&
     (*(longlong *)(param_1 + 0x28) != 0)) {
    local_c0 = 0;
    uStack_b8 = 0;
    local_b0 = 0;
    uStack_a8 = 0;
    local_a0 = 0;
    uStack_98 = 0;
    uVar7 = 0;
    local_90 = 0;
    local_88 = 0;
    cVar4 = FUN_14001b080(param_1,*(longlong *)(param_1 + 8),&local_c0);
    if (cVar4 != '\0') {
      if (*(longlong *)(param_1 + 0x40) == 0) {
        puVar5 = (undefined8 *)FUN_1400f3188(0x50);
        local_c8 = puVar5;
        if (puVar5 != (undefined8 *)0x0) {
          *puVar5 = 0;
          puVar5[1] = 0;
          puVar5[2] = 0;
          puVar5[3] = 0;
          puVar5[4] = 0;
          puVar5[5] = 0;
          puVar5[6] = 0;
          puVar5[7] = 0;
          puVar5[8] = 0;
          puVar5[9] = 0;
          puVar6 = (undefined8 *)FUN_140105124(&local_e8,0,0);
          local_f8 = 1;
          uVar7 = FUN_140104cac(puVar5,*(undefined8 *)(param_1 + 0x28),DAT_140402680,*puVar6);
        }
        *(undefined8 *)(param_1 + 0x40) = uVar7;
      }
      local_e8 = _DAT_140398920;
      uStack_e0 = _UNK_140398928;
      FUN_140105b60(*(undefined8 *)(param_1 + 0x28),&local_e8);
      FUN_140010d80(param_1);
      FUN_140011130(param_1,&local_c0);
      FUN_1400120e0(param_1,&local_c0);
      FUN_140012730(param_1,&local_c0);
      fVar3 = DAT_140398620;
      fVar2 = DAT_140398604;
      if (*(char *)(param_2 + 6) == '\0') {
        fVar12 = DAT_140398604;
      }
      else {
        fVar12 = DAT_140398620;
      }
      FUN_140106ed8(*(undefined8 *)(param_1 + 400),fVar12);
      if (*(char *)(param_2 + 6) == '\0') {
        fVar12 = fVar2;
      }
      else {
        fVar12 = fVar3;
      }
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x170),fVar12);
      if (*(char *)(param_2 + 5) == '\0') {
        fVar12 = fVar2;
      }
      else {
        fVar12 = fVar3;
      }
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x198),fVar12);
      if (*(char *)(param_2 + 8) == '\0') {
        fVar12 = fVar2;
      }
      else {
        fVar12 = fVar3;
      }
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1e0),fVar12);
      if (*(char *)(param_2 + 9) == '\0') {
        fVar12 = fVar2;
      }
      else {
        fVar12 = fVar3;
      }
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1e8),fVar12);
      if (*(char *)(param_2 + 9) == '\0') {
        fVar12 = fVar2;
      }
      else {
        fVar12 = fVar3;
      }
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1f0),fVar12);
      if (*(char *)(param_2 + 10) == '\0') {
        fVar12 = fVar2;
      }
      else {
        fVar12 = fVar3;
      }
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1d0),fVar12);
      puVar5 = (undefined8 *)(param_1 + 0x1f8);
      lVar8 = 0xf;
      do {
        if (*(char *)(param_2 + 10) == '\0') {
          fVar12 = fVar2;
        }
        else {
          fVar12 = fVar3;
        }
        FUN_140106ed8(*puVar5,fVar12);
        puVar5 = puVar5 + 1;
        lVar8 = lVar8 + -1;
      } while (lVar8 != 0);
      FUN_1400137e0(param_1,&local_c0);
      FUN_140015ab0(param_1,&local_c0,0);
      FUN_140015d10(param_1,&local_c0,0);
      FUN_140016760(param_1,&local_c0);
      *(undefined1 *)(param_1 + 0x2c8) = 0;
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x138),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x140),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x150),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x158),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x160),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x168),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x178),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x180),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x188),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c0),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c8),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1d8),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1a8),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1b0),fVar2);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1b8),fVar2);
      FUN_140015130(param_1,&local_c0,param_2,0);
      FUN_140014f90(param_1,&local_c0,param_2);
      FUN_1400135e0(param_1,&local_c0,param_2);
      FUN_140016e10(param_1,&local_c0,param_2,0);
      FUN_140016f50(param_1,&local_c0,param_2,0);
      FUN_1400170f0(param_1,&local_c0,param_2);
      *(undefined1 *)(param_1 + 0x2c8) = 1;
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x138),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x140),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x150),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x158),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x160),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x168),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x178),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x180),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x188),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c0),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1c8),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1d8),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1a8),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1b0),fVar3);
      FUN_140106ed8(*(undefined8 *)(param_1 + 0x1b8),fVar3);
      FUN_140015130(param_1,&local_c0,param_2,0);
      FUN_140014f90(param_1,&local_c0,param_2);
      FUN_1400135e0(param_1,&local_c0,param_2);
      FUN_140016e10(param_1,&local_c0,param_2,0);
      FUN_140016f50(param_1,&local_c0,param_2,0);
      FUN_1400170f0(param_1,&local_c0,param_2);
      puVar5 = *(undefined8 **)(*(longlong *)(param_1 + 0x20) + 0x208);
      for (puVar6 = *(undefined8 **)(*(longlong *)(param_1 + 0x20) + 0x200); puVar6 != puVar5;
          puVar6 = puVar6 + 2) {
        (**(code **)(*(longlong *)*puVar6 + 8))((longlong *)*puVar6,param_1,&local_c0);
      }
      FUN_140017ca0(param_1,&local_c0);
      FUN_1400174d0(param_1,&local_c0);
      FUN_1400176e0(param_1,&local_c0);
      FUN_140017930(param_1,&local_c0);
      dVar10 = DAT_140398678;
      lVar8 = *(longlong *)(param_1 + 8);
      if ((*(char *)(lVar8 + 0x170) != '\0') && (*(char *)(lVar8 + 0x30) == '\0')) {
        dVar11 = (double)(*(int *)(lVar8 + 0x178) - (int)local_90) / (double)local_88;
        dVar9 = (double)FUN_1402a8ee4((DAT_140398678 - dVar11) * (double)uStack_b8._4_4_ +
                                      (double)local_c0._4_4_ * dVar11);
        dVar11 = (double)((float)(*(int *)(*(longlong *)(param_1 + 8) + 0x17c) +
                                 *(int *)(*(longlong *)(param_1 + 8) + 0x174)) * DAT_1403985ec);
        dVar10 = (double)FUN_1402a8ee4((dVar10 - dVar11) * (double)(int)local_c0 +
                                       (double)(int)uStack_b8 * dVar11);
        dVar11 = (double)FUN_1402a8ee4();
        local_80 = (float)(int)dVar11 + fVar3;
        fStack_7c = (float)(int)dVar9 - DAT_1403986f0;
        fStack_74 = (float)(int)dVar9 + DAT_1403986f0;
        local_e8 = CONCAT44(fStack_7c,local_80);
        uStack_e0 = CONCAT44(fStack_74,(float)(int)dVar10 - fVar3);
        local_70 = CONCAT44(DAT_140398690,DAT_140398690);
        fStack_78 = (float)(int)dVar10 - fVar3;
        FUN_140106ed8(*(undefined8 *)(param_1 + 0xd8),DAT_14039860c);
        uVar7 = *(undefined8 *)(param_1 + 0x28);
        uVar1 = *(undefined8 *)(param_1 + 0xd8);
        FUN_1401050f4(&local_e8,&local_80);
        FUN_1401069c4(uVar7,&local_e8,uVar1);
        FUN_140106ed8(*(undefined8 *)(param_1 + 0xd8),fVar3);
      }
      FUN_1400182a0(param_1,&local_c0);
    }
  }
  return;
}


=== FUN_140019af0 140019af0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x000140019d04) */
/* WARNING: Removing unreachable block (ram,0x000140019b9e) */
/* WARNING: Removing unreachable block (ram,0x000140019bf2) */
/* WARNING: Removing unreachable block (ram,0x000140019d54) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140019af0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  CD2DSolidColorBrush *pCVar4;
  longlong *plVar5;
  undefined8 uVar6;
  undefined8 *puVar7;
  undefined8 uVar8;
  longlong lVar9;
  uint uVar10;
  ulong *puVar11;
  undefined1 auStackY_148 [32];
  CD2DSolidColorBrush *local_f8;
  undefined8 uStack_f0;
  undefined4 local_e8;
  undefined8 local_e4;
  uint local_d8;
  longlong local_d0 [3];
  longlong local_b8;
  longlong lStack_b0;
  undefined4 local_a8;
  undefined8 local_a4;
  undefined8 uStack_9c;
  undefined4 local_94;
  undefined8 local_90;
  undefined8 uStack_88;
  undefined4 local_80;
  undefined8 local_7c;
  undefined8 uStack_74;
  undefined4 local_6c;
  undefined8 local_68;
  undefined8 uStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStackY_148;
  uVar8 = 0;
  uVar10 = 0;
  local_d8 = 0;
  if (*(longlong *)(param_1 + 0x28) != 0) {
    pCVar4 = (CD2DSolidColorBrush *)FUN_1400f3188(0x20);
    uVar3 = DAT_140398770;
    local_f8 = pCVar4;
    if (pCVar4 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)pCVar4 = 0;
      *(undefined8 *)(pCVar4 + 8) = 0;
      *(undefined8 *)(pCVar4 + 0x10) = 0;
      *(undefined8 *)(pCVar4 + 0x18) = 0;
      plVar5 = (longlong *)FUN_140101490();
      if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_b8 = (**(code **)(*plVar5 + 0x18))(plVar5);
      local_b8 = local_b8 + 0x18;
      FUN_140005a10(&local_b8,&DAT_14034796c,0);
      local_d8 = 1;
      plVar5 = (longlong *)FUN_140101490();
      if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_d0[0] = (**(code **)(*plVar5 + 0x18))(plVar5);
      local_d0[0] = local_d0[0] + 0x18;
      FUN_140005a10(local_d0,L"MS Gothic",9);
      uVar10 = 3;
      local_d8 = 3;
      uVar6 = FUN_1401051dc(pCVar4,*(undefined8 *)(param_1 + 0x28),local_d0,uVar3);
    }
    *(undefined8 *)(param_1 + 200) = uVar6;
    if ((uVar10 & 2) != 0) {
      uVar10 = uVar10 & 0xfffffffd;
      LOCK();
      piVar1 = (int *)(local_d0[0] + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_d0[0] + -0x18) + 8))();
      }
    }
    if ((uVar10 & 1) != 0) {
      uVar10 = uVar10 & 0xfffffffe;
      LOCK();
      piVar1 = (int *)(local_b8 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_b8 + -0x18) + 8))();
      }
    }
    pCVar4 = (CD2DSolidColorBrush *)FUN_1400f3188(0x20);
    local_f8 = pCVar4;
    if (pCVar4 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)pCVar4 = 0;
      *(undefined8 *)(pCVar4 + 8) = 0;
      *(undefined8 *)(pCVar4 + 0x10) = 0;
      *(undefined8 *)(pCVar4 + 0x18) = 0;
      plVar5 = (longlong *)FUN_140101490();
      if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_d0[0] = (**(code **)(*plVar5 + 0x18))(plVar5);
      local_d0[0] = local_d0[0] + 0x18;
      FUN_140005a10(local_d0,&DAT_14034796c,0);
      local_d8 = uVar10 | 4;
      plVar5 = (longlong *)FUN_140101490();
      if (plVar5 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_b8 = (**(code **)(*plVar5 + 0x18))(plVar5);
      local_b8 = local_b8 + 0x18;
      FUN_140005a10(&local_b8,&DAT_14034796c,0);
      uVar10 = uVar10 | 0xc;
      local_d8 = uVar10;
      uVar6 = FUN_1401051dc(pCVar4,*(undefined8 *)(param_1 + 0x28),&local_b8,uVar3);
    }
    *(undefined8 *)(param_1 + 0xd0) = uVar6;
    if ((uVar10 & 8) != 0) {
      uVar10 = uVar10 & 0xfffffff7;
      LOCK();
      piVar1 = (int *)(local_b8 + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_b8 + -0x18) + 8))();
      }
    }
    if ((uVar10 & 4) != 0) {
      LOCK();
      piVar1 = (int *)(local_d0[0] + -8);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 < 2) {
        (**(code **)(**(longlong **)(local_d0[0] + -0x18) + 8))();
      }
    }
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xcccccc,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0xd8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x555555,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0xe8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x222222,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0xf0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x999999,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0xe0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0xf8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xffffff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x100) = uVar6;
    pCVar4 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    local_f8 = pCVar4;
    if (pCVar4 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)pCVar4 = 0;
      *(undefined8 *)(pCVar4 + 8) = 0;
      *(undefined8 *)(pCVar4 + 0x10) = 0;
      *(undefined8 *)(pCVar4 + 0x18) = 0;
      *(undefined8 *)(pCVar4 + 0x20) = 0;
      *(undefined8 *)(pCVar4 + 0x28) = 0;
      *(undefined8 *)(pCVar4 + 0x30) = 0;
      *(undefined8 *)(pCVar4 + 0x38) = 0;
      plVar5 = (longlong *)FUN_140105aec(local_d0,0xcc803f,0x56);
      local_b8 = *plVar5;
      lStack_b0 = plVar5[1];
      uVar6 = FUN_140105194(pCVar4,*(undefined8 *)(param_1 + 0x28),&local_b8,0);
    }
    *(undefined8 *)(param_1 + 0x110) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xcc803f,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x108) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x6262df,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x118) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x55aaff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x120) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x22ee22,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x128) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x6666ff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x130) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xcc,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x138) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xcccc,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x140) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x40ccbf,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x148) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x887777,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x150) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xeeee00,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x158) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x770000,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x160) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xee3300,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x168) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xffee00,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x170) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x178) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x77ee,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x180) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xeeeeee,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x188) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x55aaff,0x80,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1a0) = uVar6;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xd74fa5,0xac);
    local_a4 = *puVar7;
    uStack_9c = puVar7[1];
    local_a8 = 0;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xffff00,0xac);
    local_90 = *puVar7;
    uStack_88 = puVar7[1];
    local_94 = 0x3ec00000;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xffff00,0xac);
    local_7c = *puVar7;
    uStack_74 = puVar7[1];
    local_80 = 0x3f200000;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xaf4fd6,0xac);
    uVar10 = DAT_140398620;
    local_68 = *puVar7;
    uStack_60 = puVar7[1];
    local_6c = 0x3f800000;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188();
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      *(undefined8 *)(local_f8 + 0x40) = 0;
      *(undefined8 *)(local_f8 + 0x48) = 0;
      *(undefined8 *)(local_f8 + 0x50) = 0;
      *(undefined8 *)(local_f8 + 0x58) = 0;
      *(undefined8 *)(local_f8 + 0x60) = 0;
      *(undefined8 *)(local_f8 + 0x68) = 0;
      *(undefined8 *)(local_f8 + 0x70) = 0;
      local_b8 = 0;
      lStack_b0 = (ulonglong)uVar10 << 0x20;
      uVar6 = FUN_140104fa4(local_f8,*(undefined8 *)(param_1 + 0x28),&local_a8,4);
    }
    *(undefined8 *)(param_1 + 400) = uVar6;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xad50d8,0xac);
    local_a4 = *puVar7;
    uStack_9c = puVar7[1];
    local_a8 = 0;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xe4ff,0xac);
    local_90 = *puVar7;
    uStack_88 = puVar7[1];
    local_94 = 0x3ec00000;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xe4ff,0xac);
    local_7c = *puVar7;
    uStack_74 = puVar7[1];
    local_80 = 0x3f200000;
    puVar7 = (undefined8 *)FUN_140105aec(&local_f8,0xd64fa6);
    local_68 = *puVar7;
    uStack_60 = puVar7[1];
    local_6c = 0x3f800000;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188();
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      *(undefined8 *)(local_f8 + 0x40) = 0;
      *(undefined8 *)(local_f8 + 0x48) = 0;
      *(undefined8 *)(local_f8 + 0x50) = 0;
      *(undefined8 *)(local_f8 + 0x58) = 0;
      *(undefined8 *)(local_f8 + 0x60) = 0;
      *(undefined8 *)(local_f8 + 0x68) = 0;
      *(undefined8 *)(local_f8 + 0x70) = 0;
      local_b8 = 0;
      lStack_b0 = (ulonglong)uVar10 << 0x20;
      uVar6 = FUN_140104fa4(local_f8,*(undefined8 *)(param_1 + 0x28),&local_a8,4);
    }
    *(undefined8 *)(param_1 + 0x198) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xff00,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1a8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xff00ff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1b0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xffffff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1b8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xff00ff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1c0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xff005e,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1c8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xbb00ff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1d0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xab57ff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1d8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xff00,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1e0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xff00,0x40,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1e8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xffee00,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x1f0) = uVar6;
    puVar11 = &DAT_140348d20;
    puVar7 = (undefined8 *)(param_1 + 0x1f8);
    do {
      local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
      if (local_f8 == (CD2DSolidColorBrush *)0x0) {
        uVar6 = 0;
      }
      else {
        *(undefined8 *)local_f8 = 0;
        *(undefined8 *)(local_f8 + 8) = 0;
        *(undefined8 *)(local_f8 + 0x10) = 0;
        *(undefined8 *)(local_f8 + 0x18) = 0;
        *(undefined8 *)(local_f8 + 0x20) = 0;
        *(undefined8 *)(local_f8 + 0x28) = 0;
        *(undefined8 *)(local_f8 + 0x30) = 0;
        *(undefined8 *)(local_f8 + 0x38) = 0;
        uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                          (local_f8,*(CRenderTarget **)(param_1 + 0x28),*puVar11,0xff,
                           (CD2DBrushProperties *)0x0,1);
      }
      *puVar7 = uVar6;
      puVar7 = puVar7 + 1;
      puVar11 = puVar11 + 1;
    } while ((longlong)puVar11 < 0x140348d5c);
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xffffff,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x270) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x278) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0xfffffff,0x40,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x280) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x2e2e2e,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x288) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x4d4d4d,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x290) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x999999,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x298) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x999999,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x2a0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x1f1f1f,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x2a8) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 == (CD2DSolidColorBrush *)0x0) {
      uVar6 = 0;
    }
    else {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar6 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x2e2e2e,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x2b0) = uVar6;
    local_f8 = (CD2DSolidColorBrush *)FUN_1400f3188(0x40);
    if (local_f8 != (CD2DSolidColorBrush *)0x0) {
      *(undefined8 *)local_f8 = 0;
      *(undefined8 *)(local_f8 + 8) = 0;
      *(undefined8 *)(local_f8 + 0x10) = 0;
      *(undefined8 *)(local_f8 + 0x18) = 0;
      *(undefined8 *)(local_f8 + 0x20) = 0;
      *(undefined8 *)(local_f8 + 0x28) = 0;
      *(undefined8 *)(local_f8 + 0x30) = 0;
      *(undefined8 *)(local_f8 + 0x38) = 0;
      uVar8 = CD2DSolidColorBrush::CD2DSolidColorBrush
                        (local_f8,*(CRenderTarget **)(param_1 + 0x28),0x999999,0xff,
                         (CD2DBrushProperties *)0x0,1);
    }
    *(undefined8 *)(param_1 + 0x2b8) = uVar8;
    local_b8 = 0x4080000040800000;
    lVar9 = FUN_140105a08();
    FUN_140106aec(lVar9,0,0);
    local_f8 = _DAT_1403988f0;
    uStack_f0 = _UNK_1403988f8;
    local_e8 = 0x41200000;
    local_e4 = 5;
    (**(code **)(**(longlong **)(lVar9 + 0x18) + 0x58))
              (*(longlong **)(lVar9 + 0x18),&local_f8,&local_b8,2);
  }
  return;
}


