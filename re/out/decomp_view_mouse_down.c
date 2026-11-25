=== FUN_1400e5f60 1400e5f60

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e5f60(longlong param_1,uint param_2,undefined8 param_3,char param_4)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 *puVar4;
  char cVar5;
  undefined1 uVar6;
  HWND pHVar7;
  longlong *plVar8;
  longlong lVar9;
  UINT_PTR UVar10;
  undefined8 *puVar11;
  undefined8 uVar12;
  undefined8 uVar13;
  undefined1 auStack_d8 [32];
  char local_b8;
  undefined1 local_a8 [88];
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  if (((param_2 & 8) == 0) && (DAT_1404066cc != 0x8045)) {
    uVar13 = 0;
  }
  else {
    uVar13 = 1;
  }
  if (DAT_1404066c8 == 0x8026) {
    uVar12 = 8;
  }
  else if (DAT_1404066c8 - 0x8027U < 2) {
    uVar12 = 9;
  }
  else {
    uVar12 = 10;
    if (1 < DAT_1404066c8 - 0x8029U) {
      uVar12 = 0;
    }
  }
  FUN_1400e2ed0(param_1,local_a8,uVar12,uVar13);
  if (DAT_140406702 != '\0') {
    *(undefined1 *)(*(longlong *)(param_1 + 0xf8) + 0x170) = 0;
  }
  local_b8 = '\0';
  FUN_1400af370(*(undefined8 *)(param_1 + 0xf8));
  plVar8 = (longlong *)(param_1 + 0x400);
  if (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x30) == '\0') {
    plVar8 = (longlong *)(param_1 + 1000);
  }
  puVar11 = (undefined8 *)*plVar8;
  puVar4 = (undefined8 *)plVar8[1];
  cVar5 = '\0';
  if (puVar11 != puVar4) {
    do {
      if ((param_4 == '\0') ||
         (cVar5 = (**(code **)(*(longlong *)*puVar11 + 0x28))(), cVar5 == '\0')) {
        plVar8 = (longlong *)*puVar11;
        cVar5 = (**(code **)(*plVar8 + 0x40))(plVar8,param_1,local_a8,param_2);
      }
      else {
        plVar8 = (longlong *)*puVar11;
        cVar5 = (**(code **)(*plVar8 + 0x48))(plVar8,param_1,local_a8,param_2);
      }
      if (cVar5 != '\0') {
        FUN_1400d4ad0(plVar8 + 1,local_a8);
        plVar8[0xd] = param_1;
        if ((*(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf0) !=
             *(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf8)) &&
           (cVar5 = (**(code **)(*(longlong *)*puVar11 + 0x30))(), cVar5 != '\0')) {
          lVar9 = *(longlong *)(param_1 + 0xf8);
          if (*(longlong *)(lVar9 + 0xf0) != *(longlong *)(lVar9 + 0xf8)) {
            FUN_140020260();
            *(undefined8 *)(lVar9 + 0xf8) = *(undefined8 *)(lVar9 + 0xf0);
          }
          local_b8 = '\x01';
        }
        pHVar7 = SetCapture(*(HWND *)(param_1 + 0x40));
        CWnd::FromHandle(pHVar7);
        lVar9 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
        if ((*(int *)(lVar9 + 0x10) < 1) &&
           (*(longlong *)(lVar9 + 0x28) != *(longlong *)(lVar9 + 0x30))) {
          FUN_140020260();
          *(undefined8 *)(lVar9 + 0x30) = *(undefined8 *)(lVar9 + 0x28);
        }
        *(int *)(lVar9 + 0x10) = *(int *)(lVar9 + 0x10) + 1;
        puVar4 = *(undefined8 **)(param_1 + 0xf8);
        if (puVar11[1] != 0) {
          LOCK();
          piVar2 = (int *)(puVar11[1] + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        uVar13 = puVar11[1];
        *puVar4 = *puVar11;
        plVar8 = (longlong *)puVar4[1];
        puVar4[1] = uVar13;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar8 + 1;
          lVar9 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
            (**(code **)*plVar8)(plVar8);
            LOCK();
            piVar2 = (int *)((longlong)plVar8 + 0xc);
            iVar3 = *piVar2;
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (iVar3 == 1) {
              (**(code **)(*plVar8 + 8))(plVar8);
            }
          }
        }
        if ((param_4 == '\0') ||
           (cVar5 = (**(code **)(*(longlong *)*puVar11 + 0x28))(), cVar5 == '\0')) {
          uVar6 = (**(code **)(*(longlong *)**(undefined8 **)(param_1 + 0xf8) + 0x58))
                            ((longlong *)**(undefined8 **)(param_1 + 0xf8),param_2,param_3);
        }
        else {
          uVar6 = (**(code **)(*(longlong *)**(undefined8 **)(param_1 + 0xf8) + 0x68))
                            ((longlong *)**(undefined8 **)(param_1 + 0xf8),param_2,param_3);
        }
        *(undefined1 *)(*(longlong *)(param_1 + 0xf8) + 0x10) = uVar6;
        plVar8 = (longlong *)**(longlong **)(param_1 + 0xf8);
        if ((char)plVar8[0xe] == '\0') {
          uVar6 = (**(code **)(*plVar8 + 0x80))(plVar8,param_2,param_3);
        }
        else {
          uVar6 = 0;
        }
        *(undefined1 *)(*(longlong *)(param_1 + 0xf8) + 0x12) = uVar6;
        cVar5 = local_b8;
        goto LAB_1400e6238;
      }
      puVar11 = puVar11 + 2;
    } while (puVar11 != puVar4);
    cVar5 = '\0';
  }
LAB_1400e6238:
  plVar8 = *(longlong **)(param_1 + 0xf8);
  if (((plVar8[0x1e] == plVar8[0x1f]) || (*plVar8 != 0)) || (DAT_1404066cc == 0x8045)) {
    if (cVar5 != '\0') goto LAB_1400e627e;
  }
  else {
    FUN_140020260();
    plVar8[0x1f] = plVar8[0x1e];
LAB_1400e627e:
    lVar9 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if ((*(longlong *)(lVar9 + 0x30) - *(longlong *)(lVar9 + 0x28) & 0xfffffffffffffff0U) == 0) {
      FUN_1400f576c(param_1);
      plVar8 = (longlong *)FUN_14010423c();
      lVar9 = 0;
      if (plVar8 != (longlong *)0x0) {
        lVar9 = (**(code **)(*plVar8 + 0xe8))(plVar8);
      }
      (**(code **)(*(longlong *)(lVar9 + 0x7d20) + 0x748))();
      goto LAB_1400e62fe;
    }
  }
  lVar9 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if (*(longlong *)(lVar9 + 0x30) - *(longlong *)(lVar9 + 0x28) >> 4 != 0) {
    FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
  }
LAB_1400e62fe:
  if (**(longlong **)(param_1 + 0xf8) == 0) {
    if (DAT_1404066cc == 0x8045) {
      FUN_1400e4090(param_1);
    }
  }
  else {
    UVar10 = SetTimer(*(HWND *)(param_1 + 0x40),0x6001,0x96,(TIMERPROC)0x0);
    *(int *)(param_1 + 0x3e4) = (int)UVar10;
    cVar5 = (**(code **)(*(longlong *)**(undefined8 **)(param_1 + 0xf8) + 0x20))();
    if (cVar5 != '\0') {
      UVar10 = SetTimer(*(HWND *)(param_1 + 0x40),0x6002,0x3c,(TIMERPROC)0x0);
      *(int *)(*(longlong *)(param_1 + 0xf8) + 0x18) = (int)UVar10;
    }
  }
  if ((longlong *)**(longlong **)(param_1 + 0xf8) != (longlong *)0x0) {
    (**(code **)(*(longlong *)**(longlong **)(param_1 + 0xf8) + 0xa0))();
  }
  if (local_50 != (longlong *)0x0) {
    LOCK();
    plVar8 = local_50 + 1;
    lVar9 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar9 == 1) {
      (**(code **)*local_50)(local_50);
      LOCK();
      piVar2 = (int *)((longlong)local_50 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*local_50 + 8))(local_50);
      }
    }
  }
  return;
}


=== FUN_1400e2ed0 1400e2ed0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

tagPOINT FUN_1400e2ed0(longlong param_1,tagPOINT param_2,undefined4 param_3,undefined1 param_4)

{
  BOOL BVar1;
  undefined1 auStack_98 [32];
  undefined *local_78;
  undefined4 local_70;
  undefined1 local_68;
  tagPOINT local_48 [2];
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  local_48[0] = param_2;
  BVar1 = GetCursorPos(local_48);
  if (BVar1 == 0) {
    *(undefined8 *)param_2 = 0;
    *(undefined8 *)((longlong)param_2 + 8) = 0;
    *(undefined8 *)((longlong)param_2 + 0x10) = 0;
    *(undefined8 *)((longlong)param_2 + 0x18) = 0;
    *(undefined8 *)((longlong)param_2 + 0x20) = 0;
    *(undefined8 *)((longlong)param_2 + 0x28) = 0;
    *(undefined8 *)((longlong)param_2 + 0x30) = 0;
    *(undefined8 *)((longlong)param_2 + 0x38) = 0;
    *(undefined8 *)((longlong)param_2 + 0x40) = 0;
    *(undefined8 *)((longlong)param_2 + 0x48) = 0;
    *(undefined8 *)((longlong)param_2 + 0x50) = 0;
    *(undefined8 *)((longlong)param_2 + 0x58) = 0;
    *(undefined1 *)param_2 = 0;
    *(undefined8 *)((longlong)param_2 + 4) = 0;
    *(undefined8 *)((longlong)param_2 + 0xc) = 0;
    *(undefined8 *)((longlong)param_2 + 0x14) = 0;
    *(undefined8 *)((longlong)param_2 + 0x1c) = 0;
    *(undefined8 *)((longlong)param_2 + 0x24) = 0;
    *(undefined8 *)((longlong)param_2 + 0x2c) = 0;
    *(undefined8 *)((longlong)param_2 + 0x34) = 0;
    *(undefined8 *)((longlong)param_2 + 0x3c) = 0;
    *(undefined8 *)((longlong)param_2 + 0x44) = 0;
    *(undefined8 *)((longlong)param_2 + 0x50) = 0;
    *(undefined8 *)((longlong)param_2 + 0x58) = 0;
  }
  else {
    ScreenToClient(*(HWND *)(param_1 + 0x40),local_48);
    local_78 = &DAT_1404067a8;
    local_70 = param_3;
    local_68 = param_4;
    FUN_14000db10(param_1 + 0x108,param_2,(int)((float)local_48[0].x * *(float *)(param_1 + 0x3d8)),
                  (int)((float)local_48[0].y * *(float *)(param_1 + 0x3dc)));
  }
  return param_2;
}


=== FUN_14000e240 14000e240

undefined1 * FUN_14000e240(longlong param_1,undefined1 *param_2,int param_3,int param_4)

{
  double dVar1;
  char cVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  double dVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  undefined8 local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  undefined4 local_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  int local_60;
  
  *param_2 = 0;
  *(undefined8 *)(param_2 + 4) = 0;
  *(undefined8 *)(param_2 + 0xc) = 0;
  *(undefined8 *)(param_2 + 0x14) = 0;
  *(undefined8 *)(param_2 + 0x1c) = 0;
  *(undefined8 *)(param_2 + 0x24) = 0;
  *(undefined8 *)(param_2 + 0x2c) = 0;
  *(undefined8 *)(param_2 + 0x34) = 0;
  *(undefined8 *)(param_2 + 0x3c) = 0;
  *(undefined8 *)(param_2 + 0x44) = 0;
  *(undefined8 *)(param_2 + 0x50) = 0;
  *(undefined8 *)(param_2 + 0x58) = 0;
  local_68 = 0;
  local_60 = 0;
  local_98 = 0;
  uStack_90 = 0;
  local_88 = 0;
  uStack_80 = 0;
  local_78 = 0;
  uStack_70 = 0;
  if (((*(longlong *)(param_1 + 8) != 0) && (*(longlong *)(param_1 + 0x20) != 0)) &&
     (cVar2 = FUN_14001b080(param_1,*(longlong *)(param_1 + 8),&local_98), cVar2 != '\0')) {
    FUN_140010460(param_1,&local_b8,param_3,param_4);
    dVar1 = DAT_140398678;
    *(undefined8 *)(param_2 + 4) = local_b8;
    *(undefined8 *)(param_2 + 0xc) = uStack_b0;
    *(undefined8 *)(param_2 + 0x14) = local_a8;
    *(undefined4 *)(param_2 + 0x1c) = local_a0;
    dVar10 = (double)local_60;
    dVar11 = (double)local_98._4_4_;
    dVar9 = (double)uStack_90._4_4_;
    dVar8 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0x54) - (int)local_68) / dVar10;
    dVar8 = (double)FUN_1402a8ee4((dVar1 - dVar8) * dVar9 + dVar11 * dVar8);
    iVar5 = (int)dVar8;
    dVar10 = (double)(*(int *)(*(longlong *)(param_1 + 8) + 0x5c) - (int)local_68) / dVar10;
    dVar8 = (double)FUN_1402a8ee4((dVar1 - dVar10) * dVar9 + dVar11 * dVar10);
    iVar6 = (int)dVar8;
    iVar3 = *(int *)(*(longlong *)(param_1 + 8) + 0x50);
    iVar7 = *(int *)(*(longlong *)(param_1 + 8) + 0x58);
    iVar4 = iVar3;
    if (iVar7 <= iVar3) {
      iVar4 = iVar7;
    }
    if (iVar3 <= iVar7) {
      iVar3 = iVar7;
    }
    iVar7 = (int)((dVar1 - (double)((float)iVar4 * DAT_1403985ec)) * (double)(int)local_98 +
                 (double)(int)uStack_90 * (double)((float)iVar4 * DAT_1403985ec));
    dVar8 = (double)((float)(iVar3 + 1) * DAT_1403985ec);
    iVar3 = iVar6;
    if (iVar6 <= iVar5) {
      iVar3 = iVar5;
      iVar5 = iVar6;
    }
    iVar4 = (int)((dVar1 - dVar8) * (double)(int)local_98 + (double)(int)uStack_90 * dVar8);
    if (((iVar7 <= param_3) && (param_3 <= iVar4)) && ((iVar5 <= param_4 && (param_4 <= iVar3)))) {
      *param_2 = 1;
      *(int *)(param_2 + 0x24) = iVar5;
      *(int *)(param_2 + 0x2c) = iVar3;
      *(int *)(param_2 + 0x40) = param_3 - iVar7;
      *(int *)(param_2 + 0x20) = iVar7;
      *(int *)(param_2 + 0x44) = param_4 - iVar5;
      *(int *)(param_2 + 0x28) = iVar4;
      *(int *)(param_2 + 0x30) = param_3;
      *(int *)(param_2 + 0x34) = param_4;
      *(undefined4 *)(param_2 + 0x48) = 6;
      *(float *)(param_2 + 0x38) = ((float)param_3 - (float)iVar7) / ((float)iVar4 - (float)iVar7);
      *(float *)(param_2 + 0x3c) = ((float)param_4 - (float)iVar5) / ((float)iVar3 - (float)iVar5);
    }
  }
  return param_2;
}


