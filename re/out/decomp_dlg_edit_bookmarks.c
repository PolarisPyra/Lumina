=== DoDataExchange 140006300

/* Library Function - Multiple Matches With Same Base Name
    protected: virtual void __cdecl CMFCImageEditorDialog::DoDataExchange(class CDataExchange *
   __ptr64) __ptr64
    protected: virtual void __cdecl CMFCMousePropertyPage::DoDataExchange(class CDataExchange *
   __ptr64) __ptr64
    protected: virtual void __cdecl COutlookOptionsDlg::DoDataExchange(class CDataExchange *
   __ptr64) __ptr64
   
   Library: Visual Studio 2015 Release */

void DoDataExchange(longlong param_1,undefined8 param_2)

{
  FUN_140102178(param_2,0x438,param_1 + 0x1b8);
  FUN_140102178(param_2,0x439,param_1 + 0x390);
  FUN_140102178(param_2,0x3e9,param_1 + 0x480);
  FUN_140102178(param_2,0x3ea,param_1 + 0x570);
  return;
}


=== FUN_140006380 140006380

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_140006380(longlong param_1)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  uint uVar7;
  ulonglong uVar8;
  undefined8 *puVar9;
  double dVar10;
  undefined8 extraout_XMM0_Qa;
  longlong local_38 [4];
  
  FUN_1400ffcbc();
  if (*(char *)(param_1 + 400) != '\0') {
    FUN_14008f360(*(undefined8 *)(param_1 + 0x198));
  }
  FUN_14008e200(param_1);
  uVar7 = GetDpiForWindow(*(undefined8 *)(param_1 + 0x40));
  dVar10 = (double)uVar7 / _DAT_140398700;
  uVar8 = SendMessageW(*(HWND *)(param_1 + 0x1f8),0x1037,0,0);
  SendMessageW(*(HWND *)(param_1 + 0x1f8),0x1036,0,uVar8 & 0xffffffff | 0x20);
  puVar9 = (undefined8 *)FUN_1400c0ae0(extraout_XMM0_Qa,local_38,0x21a);
  CListCtrl::InsertColumn
            ((CListCtrl *)(param_1 + 0x1b8),0,(wchar_t *)*puVar9,0,
             (int)((float)dVar10 * _DAT_1403987d0),-1);
  LOCK();
  piVar1 = (int *)(local_38[0] + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_38[0] + -0x18) + 8))();
  }
  puVar9 = (undefined8 *)FUN_1400c0ae0();
  CListCtrl::InsertColumn
            ((CListCtrl *)(param_1 + 0x1b8),1,(wchar_t *)*puVar9,0,
             (int)((float)dVar10 * _DAT_1403987ec),-1);
  LOCK();
  piVar1 = (int *)(local_38[0] + -8);
  iVar2 = *piVar1;
  *piVar1 = *piVar1 + -1;
  UNLOCK();
  if (iVar2 < 2) {
    (**(code **)(**(longlong **)(local_38[0] + -0x18) + 8))();
  }
  if ((*(longlong *)(param_1 + 0x1a8) != 0) && (*(longlong *)(param_1 + 0x1b0) != 0)) {
    lVar4 = *(longlong *)(param_1 + 0x660);
    cVar3 = *(char *)((longlong)*(longlong **)(lVar4 + 8) + 0x19);
    plVar6 = *(longlong **)(lVar4 + 8);
    while (cVar3 == '\0') {
      FUN_140007c70(param_1 + 0x660,param_1 + 0x660,plVar6[2]);
      plVar5 = (longlong *)*plVar6;
      if ((char)plVar6[10] != '\0') {
        FUN_140002a40();
      }
      FUN_140004c40(plVar6,0x58);
      plVar6 = plVar5;
      cVar3 = *(char *)((longlong)plVar5 + 0x19);
    }
    *(longlong *)(lVar4 + 8) = lVar4;
    *(longlong *)lVar4 = lVar4;
    *(longlong *)(lVar4 + 0x10) = lVar4;
    *(undefined8 *)(param_1 + 0x668) = 0;
    lVar4 = *(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
    SendMessageW(*(HWND *)(param_1 + 0x1f8),0x102f,
                 (longlong)(int)(*(longlong *)(lVar4 + 0x3e0) - *(longlong *)(lVar4 + 0x3d8) >> 6),0
                );
  }
  FUN_1400fe800(param_1 + 0x480,0);
  FUN_1400fe800(param_1 + 0x570,0);
  return 1;
}


=== FUN_1400061e0 1400061e0

undefined8 * FUN_1400061e0(undefined8 *param_1,ulonglong param_2)

{
  *param_1 = CDarkListCtrl::vftable;
  param_1[0x1d] = CDarkHeaderCtrl::vftable;
  FUN_140102c58();
  FUN_140102cc4(param_1);
  if ((param_2 & 1) != 0) {
    if ((param_2 & 4) == 0) {
      FUN_1400f3180();
      return param_1;
    }
    _guard_check_icall(param_1,0x1d8);
  }
  return param_1;
}


=== FUN_1400065d0 1400065d0

void FUN_1400065d0(longlong param_1,longlong param_2,undefined8 *param_3)

{
  longlong *plVar1;
  char cVar2;
  longlong lVar3;
  code *pcVar4;
  undefined8 *puVar5;
  int iVar6;
  undefined8 *puVar7;
  undefined4 *puVar8;
  uint *puVar9;
  undefined8 *puVar10;
  void *_Buf2;
  undefined8 *puVar11;
  int local_c8;
  undefined4 local_c4;
  uint local_c0;
  uint uStack_bc;
  uint uStack_b8;
  uint uStack_b4;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined4 local_a0;
  undefined4 uStack_9c;
  undefined4 uStack_98;
  undefined4 uStack_94;
  undefined4 local_90;
  undefined4 uStack_8c;
  undefined4 uStack_88;
  undefined4 uStack_84;
  undefined1 local_80 [32];
  undefined1 local_60 [40];
  
  lVar3 = *(longlong *)(param_1 + 0x1a8);
  if (lVar3 == 0) {
    return;
  }
  if (*(longlong *)(param_1 + 0x1b0) == 0) {
    return;
  }
  if ((*(byte *)(param_2 + 0x18) & 1) != 0) {
    if (*(int *)(param_2 + 0x20) == 0) {
      lVar3 = *(longlong *)(lVar3 + 0x180);
      _Buf2 = (void *)((longlong)*(int *)(param_2 + 0x1c) * 0x40 + *(longlong *)(lVar3 + 0x3d8));
      plVar1 = (longlong *)(param_1 + 0x660);
      puVar7 = (undefined8 *)*plVar1;
      cVar2 = *(char *)((longlong)puVar7[1] + 0x19);
      puVar5 = puVar7;
      puVar10 = (undefined8 *)puVar7[1];
      while (cVar2 == '\0') {
        iVar6 = memcmp(puVar10 + 4,_Buf2,0x10);
        if (iVar6 < 0) {
          puVar11 = (undefined8 *)puVar10[2];
          puVar10 = puVar5;
        }
        else {
          puVar11 = (undefined8 *)*puVar10;
        }
        puVar5 = puVar10;
        puVar10 = puVar11;
        cVar2 = *(char *)((longlong)puVar11 + 0x19);
      }
      if ((((*(char *)((longlong)puVar5 + 0x19) != '\0') ||
           (iVar6 = memcmp(_Buf2,puVar5 + 4,0x10), iVar6 < 0)) || (puVar5 == puVar7)) ||
         (*(char *)(puVar5 + 10) == '\0')) {
        FUN_140048df0(lVar3,&local_c8,*(undefined4 *)((longlong)_Buf2 + 0x10));
        FUN_140005450(local_60,local_c4);
        FUN_140005450(local_80,local_c8 + 1);
        puVar8 = (undefined4 *)FUN_140008910(local_80,&DAT_1403484c0,2);
        local_a0 = *puVar8;
        uStack_9c = puVar8[1];
        uStack_98 = puVar8[2];
        uStack_94 = puVar8[3];
        local_90 = puVar8[4];
        uStack_8c = puVar8[5];
        uStack_88 = puVar8[6];
        uStack_84 = puVar8[7];
        *(undefined8 *)(puVar8 + 4) = 0;
        *(undefined8 *)(puVar8 + 6) = 7;
        *(undefined2 *)puVar8 = 0;
        FUN_140007f40(&local_c0,local_90,&local_a0,local_60);
        puVar9 = (uint *)FUN_1400077d0(plVar1,_Buf2);
        if ((char)puVar9[8] == '\0') {
          *puVar9 = local_c0;
          puVar9[1] = uStack_bc;
          puVar9[2] = uStack_b8;
          puVar9[3] = uStack_b4;
          *(undefined8 *)(puVar9 + 4) = local_b0;
          *(undefined8 *)(puVar9 + 6) = uStack_a8;
          local_b0 = 0;
          uStack_a8 = 7;
          local_c0 = local_c0 & 0xffff0000;
          *(undefined1 *)(puVar9 + 8) = 1;
        }
        else {
          FUN_140003010(puVar9,&local_c0);
        }
        FUN_140002a40(&local_c0);
        FUN_140002a40(&local_a0);
        FUN_140002a40(local_80);
        FUN_140002a40(local_60);
        puVar7 = (undefined8 *)FUN_1400077d0(plVar1,_Buf2);
        if (*(char *)(puVar7 + 4) == '\0') goto LAB_140006816;
        if (7 < (ulonglong)puVar7[3]) {
          puVar7 = (undefined8 *)*puVar7;
        }
        *(undefined8 **)(param_2 + 0x30) = puVar7;
      }
      puVar7 = (undefined8 *)FUN_1400077d0(plVar1,_Buf2);
      if (*(char *)(puVar7 + 4) == '\0') {
LAB_140006816:
        FUN_140006080();
        pcVar4 = (code *)swi(3);
        (*pcVar4)();
        return;
      }
    }
    else {
      if (*(int *)(param_2 + 0x20) != 1) goto LAB_140006644;
      puVar7 = (undefined8 *)
               (*(longlong *)(*(longlong *)(lVar3 + 0x180) + 0x3d8) +
               (longlong)*(int *)(param_2 + 0x1c) * 0x40 + 0x18);
    }
    if (7 < (ulonglong)puVar7[3]) {
      puVar7 = (undefined8 *)*puVar7;
    }
    *(undefined8 **)(param_2 + 0x30) = puVar7;
  }
LAB_140006644:
  *param_3 = 0;
  return;
}


=== FUN_140006820 140006820

void FUN_140006820(longlong param_1,longlong param_2,undefined8 *param_3)

{
  if ((*(longlong *)(param_1 + 0x1a8) != 0) && (*(longlong *)(param_1 + 0x1b0) != 0)) {
    FUN_1400fe800(param_1 + 0x480,~*(uint *)(param_2 + 0x18) >> 0x1f);
    FUN_1400fe800(param_1 + 0x570,~*(uint *)(param_2 + 0x18) >> 0x1f);
    if (-1 < *(int *)(param_2 + 0x18)) {
      FUN_1400e2d10(*(undefined8 *)(param_1 + 0x1b0),
                    *(undefined4 *)
                     ((longlong)*(int *)(param_2 + 0x18) * 0x40 + 0x10 +
                     *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180) + 0x3d8)));
    }
    *param_3 = 0;
  }
  return;
}


=== FUN_1400068c0 1400068c0

/* WARNING: Function: __chkstk replaced with injection: alloca_probe */
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400068c0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  char cVar6;
  int iVar7;
  int iVar8;
  longlong lVar9;
  undefined4 *puVar10;
  undefined8 *puVar11;
  ulonglong uVar12;
  undefined8 *puVar13;
  longlong lVar14;
  void *_Buf2;
  undefined1 auStack_1138 [32];
  undefined8 local_1118;
  longlong *local_1110;
  undefined8 local_1108;
  undefined8 uStack_1100;
  undefined4 local_10f8;
  uint local_10f0;
  undefined4 uStack_10ec;
  undefined4 uStack_10e8;
  undefined4 uStack_10e4;
  undefined4 local_10e0;
  undefined4 uStack_10dc;
  undefined4 uStack_10d8;
  undefined4 uStack_10d4;
  undefined4 local_10d0;
  undefined4 local_10c8;
  undefined4 uStack_10c4;
  undefined4 uStack_10c0;
  undefined4 uStack_10bc;
  undefined4 local_10b8;
  uint local_10b0;
  undefined4 uStack_10ac;
  undefined4 uStack_10a8;
  undefined4 uStack_10a4;
  undefined8 local_10a0;
  undefined8 uStack_1098;
  undefined4 local_1090;
  undefined1 local_1088 [424];
  undefined1 local_ee0;
  undefined1 local_ed8 [16];
  undefined4 *local_ec8;
  ulonglong local_38;
  undefined8 local_30;
  
  local_30 = 0x1400068e4;
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_1138;
  if ((*(longlong *)(param_1 + 0x1a8) != 0) && (*(longlong *)(param_1 + 0x1b0) != 0)) {
    iVar7 = FUN_140006110(param_1 + 0x1b8);
    if (iVar7 != -1) {
      FUN_1402d2e00(local_1088,0,0x1050);
      FUN_14003a260(local_1088);
      local_ee0 = 1;
      lVar14 = (longlong)iVar7 * 0x40;
      puVar10 = (undefined4 *)
                (*(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180) + 0x3d8) +
                lVar14);
      local_10c8 = *puVar10;
      uStack_10c4 = puVar10[1];
      uStack_10c0 = puVar10[2];
      uStack_10bc = puVar10[3];
      local_10b8 = puVar10[4];
      FUN_1400034a0(&local_10b0,puVar10 + 6);
      local_1090 = puVar10[0xe];
      lVar9 = *(longlong *)(param_1 + 0x1a8);
      if (*(longlong *)(lVar9 + 0x188) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar9 + 0x188) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_1118 = *(undefined8 *)(lVar9 + 0x180);
      plVar3 = *(longlong **)(lVar9 + 0x188);
      local_1110 = plVar3;
      FUN_140007970(local_ed8,&local_1118);
      local_ec8 = &local_10c8;
      if (plVar3 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar3 + 1;
        lVar9 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar3)(plVar3);
          LOCK();
          piVar1 = (int *)((longlong)plVar3 + 0xc);
          iVar8 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      lVar9 = FUN_1400ff748(local_1088);
      if (lVar9 == 1) {
        _Buf2 = (void *)(lVar14 + *(longlong *)
                                   (*(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180) + 0x3d8));
        puVar4 = *(undefined8 **)(param_1 + 0x660);
        cVar6 = *(char *)((longlong)puVar4[1] + 0x19);
        puVar5 = puVar4;
        puVar11 = (undefined8 *)puVar4[1];
        while (cVar6 == '\0') {
          iVar8 = memcmp(puVar11 + 4,_Buf2,0x10);
          if (iVar8 < 0) {
            puVar13 = (undefined8 *)puVar11[2];
            puVar11 = puVar5;
          }
          else {
            puVar13 = (undefined8 *)*puVar11;
          }
          puVar5 = puVar11;
          puVar11 = puVar13;
          cVar6 = *(char *)((longlong)puVar13 + 0x19);
        }
        if ((((*(char *)((longlong)puVar5 + 0x19) == '\0') &&
             (iVar8 = memcmp(_Buf2,puVar5 + 4,0x10), -1 < iVar8)) && (puVar5 != puVar4)) &&
           (*(char *)(puVar5 + 10) != '\0')) {
          FUN_140002a40(puVar5 + 6);
          *(undefined1 *)(puVar5 + 10) = 0;
        }
        local_1108 = CONCAT44(uStack_10c4,local_10c8);
        uStack_1100 = CONCAT44(uStack_10bc,uStack_10c0);
        local_10f8 = local_10b8;
        local_10f0 = local_10b0;
        uStack_10ec = uStack_10ac;
        uStack_10e8 = uStack_10a8;
        uStack_10e4 = uStack_10a4;
        local_10e0 = (undefined4)local_10a0;
        uStack_10dc = local_10a0._4_4_;
        uStack_10d8 = (undefined4)uStack_1098;
        uStack_10d4 = uStack_1098._4_4_;
        uVar12 = 0;
        local_10a0 = 0;
        uStack_1098 = 7;
        local_10b0 = local_10b0 & 0xffff0000;
        local_10d0 = local_1090;
        cVar6 = FUN_1400ca5b0(*(undefined8 *)(param_1 + 0x1a8),&local_1108);
        if (cVar6 == '\0') {
          SendMessageW(*(HWND *)(param_1 + 0x1f8),0x102a,(longlong)iVar7,0);
        }
        else {
          lVar9 = *(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
          SendMessageW(*(HWND *)(param_1 + 0x1f8),0x102f,
                       (longlong)
                       (int)(*(longlong *)(lVar9 + 0x3e0) - *(longlong *)(lVar9 + 0x3d8) >> 6),0);
          lVar9 = *(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
          if (*(longlong *)(lVar9 + 0x3e0) - *(longlong *)(lVar9 + 0x3d8) >> 6 != 0) {
            do {
              SendMessageW(*(HWND *)(param_1 + 0x1f8),0x102a,(longlong)(int)uVar12,0);
              uVar12 = uVar12 + 1;
              lVar9 = *(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
            } while (uVar12 < (ulonglong)
                              (*(longlong *)(lVar9 + 0x3e0) - *(longlong *)(lVar9 + 0x3d8) >> 6));
          }
        }
        FUN_1401643b8(*(undefined8 *)(param_1 + 0x1a8),0,0x7002,0);
      }
      FUN_140002a40(&local_10b0);
      FUN_14003a3b0(local_1088);
    }
  }
  return;
}


=== FUN_140006c20 140006c20

void FUN_140006c20(longlong param_1)

{
  int *piVar1;
  void *_Buf2;
  char cVar2;
  longlong lVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  int iVar6;
  int iVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  longlong lVar11;
  ulonglong uVar12;
  undefined8 *puVar13;
  undefined4 *puVar14;
  undefined8 *puVar15;
  longlong lVar16;
  ulonglong uVar17;
  undefined4 extraout_XMM0_Da;
  longlong local_80;
  longlong local_78;
  longlong local_70;
  undefined4 local_68;
  undefined4 uStack_64;
  undefined4 uStack_60;
  undefined4 uStack_5c;
  undefined4 local_58;
  undefined1 local_50 [32];
  undefined4 local_30;
  
  if ((*(longlong *)(param_1 + 0x1a8) != 0) && (*(longlong *)(param_1 + 0x1b0) != 0)) {
    lVar3 = *(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
    iVar6 = FUN_140006110(param_1 + 0x1b8);
    if ((iVar6 != -1) &&
       (uVar17 = (ulonglong)iVar6,
       uVar17 < (ulonglong)(*(longlong *)(lVar3 + 0x3e0) - *(longlong *)(lVar3 + 0x3d8) >> 6))) {
      plVar8 = (longlong *)FUN_1400c0ae0(extraout_XMM0_Da,&local_78,0x21c);
      local_80 = 0;
      if ((*(longlong **)(*plVar8 + -0x18) == (longlong *)0x0) ||
         (plVar9 = (longlong *)(**(code **)(**(longlong **)(*plVar8 + -0x18) + 0x20))(),
         plVar9 == (longlong *)0x0)) {
        plVar9 = (longlong *)FUN_140101490();
        plVar9 = (longlong *)(**(code **)(*plVar9 + 0x20))(plVar9);
      }
      if (plVar9 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
        FUN_140005e10(0x80004005);
      }
      local_80 = (**(code **)(*plVar9 + 0x18))();
      local_80 = local_80 + 0x18;
      FUN_140008be0(&local_80,&DAT_1403484c8,2,*plVar8,*(undefined4 *)(*plVar8 + -0x10));
      lVar11 = local_80;
      lVar16 = uVar17 * 0x40;
      local_70 = lVar16;
      puVar10 = (undefined8 *)
                FUN_140007a00(&local_68,*(longlong *)(lVar3 + 0x3d8) + 0x18 + lVar16,local_80);
      if (7 < (ulonglong)puVar10[3]) {
        puVar10 = (undefined8 *)*puVar10;
      }
      iVar7 = FUN_140100198(puVar10,0x80000034,0);
      FUN_140002a40(&local_68);
      LOCK();
      piVar1 = (int *)(lVar11 + -8);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 < 2) {
        (**(code **)(**(longlong **)(lVar11 + -0x18) + 8))();
      }
      LOCK();
      piVar1 = (int *)(local_78 + -8);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 < 2) {
        (**(code **)(**(longlong **)(local_78 + -0x18) + 8))();
      }
      if (iVar7 == 6) {
        if (uVar17 < (ulonglong)(*(longlong *)(lVar3 + 0x3e0) - *(longlong *)(lVar3 + 0x3d8) >> 6))
        {
          _Buf2 = (void *)(lVar16 + *(longlong *)(lVar3 + 0x3d8));
          puVar10 = *(undefined8 **)(param_1 + 0x660);
          cVar2 = *(char *)((longlong)puVar10[1] + 0x19);
          puVar5 = puVar10;
          puVar13 = (undefined8 *)puVar10[1];
          while (cVar2 == '\0') {
            iVar6 = memcmp(puVar13 + 4,_Buf2,0x10);
            if (iVar6 < 0) {
              puVar15 = (undefined8 *)puVar13[2];
              puVar13 = puVar5;
            }
            else {
              puVar15 = (undefined8 *)*puVar13;
            }
            puVar5 = puVar13;
            puVar13 = puVar15;
            cVar2 = *(char *)((longlong)puVar15 + 0x19);
          }
          if (((*(char *)((longlong)puVar5 + 0x19) == '\0') &&
              (iVar6 = memcmp(_Buf2,puVar5 + 4,0x10), -1 < iVar6)) && (puVar5 != puVar10)) {
            if (*(char *)((longlong)puVar5[2] + 0x19) == '\0') {
              plVar8 = *(longlong **)puVar5[2];
              cVar2 = *(char *)((longlong)plVar8 + 0x19);
              while (cVar2 == '\0') {
                plVar8 = (longlong *)*plVar8;
                cVar2 = *(char *)((longlong)plVar8 + 0x19);
              }
            }
            else {
              cVar2 = *(char *)((longlong)puVar5[1] + 0x19);
              puVar13 = (undefined8 *)puVar5[1];
              puVar10 = puVar5;
              while ((puVar15 = puVar13, cVar2 == '\0' && (puVar10 == (undefined8 *)puVar15[2]))) {
                cVar2 = *(char *)((longlong)puVar15[1] + 0x19);
                puVar13 = (undefined8 *)puVar15[1];
                puVar10 = puVar15;
              }
            }
            lVar11 = FUN_140008120(param_1 + 0x660,puVar5);
            if (*(char *)(lVar11 + 0x50) != '\0') {
              FUN_140002a40();
            }
            FUN_140004c40(lVar11,0x58);
          }
          uVar4 = *(undefined8 *)(param_1 + 0x1a8);
          puVar14 = (undefined4 *)(local_70 + *(longlong *)(lVar3 + 0x3d8));
          local_68 = *puVar14;
          uStack_64 = puVar14[1];
          uStack_60 = puVar14[2];
          uStack_5c = puVar14[3];
          local_58 = puVar14[4];
          FUN_1400034a0(local_50,puVar14 + 6);
          local_30 = puVar14[0xe];
          FUN_1400ca710(uVar4,&local_68);
          SendMessageW(*(HWND *)(param_1 + 0x1f8),0x102f,
                       (longlong)
                       (int)(*(longlong *)(lVar3 + 0x3e0) - *(longlong *)(lVar3 + 0x3d8) >> 6),0);
        }
        uVar12 = *(longlong *)(lVar3 + 0x3e0) - *(longlong *)(lVar3 + 0x3d8) >> 6;
        if (uVar12 == 0) {
          FUN_1400fe800(param_1 + 0x480);
          FUN_1400fe800(param_1 + 0x570,0);
        }
        else if (uVar12 <= uVar17) {
          CListCtrl::SetItemState((CListCtrl *)(param_1 + 0x1b8),(int)uVar12 + -1,2,2);
        }
        FUN_1401643b8(*(undefined8 *)(param_1 + 0x1a8),0,0x7002,0);
      }
    }
  }
  return;
}


=== FUN_140006fd0 140006fd0

/* WARNING: Function: __chkstk replaced with injection: alloca_probe */
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140006fd0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  uchar auVar4 [8];
  ulonglong uVar5;
  ulonglong uVar6;
  ulonglong uVar7;
  ulonglong uVar8;
  ulong uVar9;
  int iVar10;
  HRESULT HVar11;
  undefined4 *puVar12;
  undefined8 uVar13;
  undefined8 *puVar14;
  ulonglong *puVar15;
  longlong lVar16;
  undefined4 uVar17;
  undefined1 auStack_12c8 [32];
  undefined4 local_12a8;
  undefined4 uStack_12a4;
  undefined4 uStack_12a0;
  undefined4 uStack_129c;
  undefined4 local_1298;
  undefined4 uStack_1294;
  undefined4 uStack_1290;
  undefined4 uStack_128c;
  ulonglong local_1288;
  longlong *plStack_1280;
  ulonglong local_1278;
  ulonglong uStack_1270;
  undefined4 local_1268;
  undefined4 uStack_1264;
  undefined4 uStack_1260;
  undefined4 uStack_125c;
  undefined4 local_1258;
  undefined4 uStack_1254;
  undefined4 uStack_1250;
  undefined4 uStack_124c;
  undefined4 local_1248;
  undefined4 uStack_1244;
  undefined4 uStack_1240;
  undefined4 uStack_123c;
  undefined4 local_1238;
  undefined4 uStack_1234;
  undefined4 uStack_1230;
  undefined4 uStack_122c;
  undefined1 local_1228 [32];
  undefined1 local_1208 [32];
  undefined1 local_11e8 [32];
  undefined1 local_11c8 [32];
  undefined1 local_11a8 [32];
  undefined1 local_1188 [32];
  undefined1 local_1168 [32];
  GUID local_1148;
  undefined4 local_1138;
  undefined4 uStack_1134;
  undefined4 uStack_1130;
  undefined4 uStack_112c;
  undefined8 local_1128;
  uchar auStack_1120 [8];
  undefined4 local_1118;
  undefined8 local_1110;
  undefined8 uStack_1108;
  undefined8 local_1100;
  undefined8 uStack_10f8;
  undefined4 local_10f0;
  undefined8 local_10e8;
  uchar auStack_10e0 [8];
  undefined4 local_10d8;
  undefined4 local_10d0;
  undefined4 uStack_10cc;
  undefined4 uStack_10c8;
  undefined4 uStack_10c4;
  undefined4 local_10c0;
  undefined4 uStack_10bc;
  undefined4 uStack_10b8;
  undefined4 uStack_10b4;
  undefined4 local_10b0;
  undefined1 local_10a8 [432];
  undefined1 local_ef8 [16];
  undefined8 *local_ee8;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_12c8;
  if ((*(longlong *)(param_1 + 0x1a8) != 0) && (*(longlong *)(param_1 + 0x1b0) != 0)) {
    FUN_1402d2e00(local_10a8,0,0x1050);
    FUN_14003a260(local_10a8);
    local_1128 = 0;
    auStack_1120[0] = '\0';
    auStack_1120[1] = '\0';
    auStack_1120[2] = '\0';
    auStack_1120[3] = '\0';
    auStack_1120[4] = '\0';
    auStack_1120[5] = '\0';
    auStack_1120[6] = '\0';
    auStack_1120[7] = '\0';
    local_1118 = 0;
    uStack_1108 = 0;
    local_1100 = 0;
    uStack_10f8 = 7;
    local_1110 = 0;
    local_10f0 = 0;
    uVar13 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
    lVar16 = *(longlong *)(param_1 + 0x1b0);
    if (*(longlong *)(lVar16 + 0x100) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar16 + 0x100) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar3 = *(longlong **)(lVar16 + 0x100);
    FUN_140048df0(uVar13,&local_1148,*(undefined4 *)(*(longlong *)(lVar16 + 0xf8) + 0x28));
    if (plVar3 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar3 + 1;
      lVar16 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar16 == 1) {
        (**(code **)*plVar3)(plVar3);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar10 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar10 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
    FUN_140005450(&local_1268,local_1148._4_4_);
    uVar9 = local_1148.Data1;
    FUN_140005450(&local_1248,local_1148.Data1 + 1);
    puVar12 = (undefined4 *)FUN_140008910(&local_1248,&DAT_1403484c0,2);
    local_12a8 = *puVar12;
    uStack_12a4 = puVar12[1];
    uStack_12a0 = puVar12[2];
    uStack_129c = puVar12[3];
    local_1298 = puVar12[4];
    uStack_1294 = puVar12[5];
    uStack_1290 = puVar12[6];
    uStack_128c = puVar12[7];
    *(undefined8 *)(puVar12 + 4) = 0;
    *(undefined8 *)(puVar12 + 6) = 7;
    *(undefined2 *)puVar12 = 0;
    FUN_140007f40(&local_10e8,local_1298,&local_12a8,&local_1268);
    FUN_140002a40(&local_12a8);
    FUN_140002a40(&local_1248);
    FUN_140002a40(&local_1268);
    uVar13 = *(undefined8 *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
    lVar16 = *(longlong *)(param_1 + 0x1b0);
    if (*(longlong *)(lVar16 + 0x100) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar16 + 0x100) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1288 = *(ulonglong *)(lVar16 + 0xf8);
    plVar3 = *(longlong **)(lVar16 + 0x100);
    plStack_1280 = plVar3;
    uVar17 = FUN_140048b30(uVar13,*(undefined4 *)(local_1288 + 0x28));
    iVar10 = FUN_140008b20(&DAT_14034851c,uVar17);
    FUN_140003e70(&local_12a8,(longlong)iVar10,0);
    puVar12 = &local_12a8;
    if (7 < CONCAT44(uStack_128c,uStack_1290)) {
      puVar12 = (undefined4 *)CONCAT44(uStack_12a4,local_12a8);
    }
    FUN_140008b80(puVar12,(longlong)iVar10 + 1,&DAT_14034851c,uVar17);
    FUN_140005450(local_11a8,local_1148._4_4_);
    FUN_140005450(local_11c8,uVar9 + 1);
    lVar16 = *(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
    uVar13 = FUN_140008990(local_1168,
                           (*(longlong *)(lVar16 + 0x3e0) - *(longlong *)(lVar16 + 0x3d8) >> 6) + 1)
    ;
    uVar13 = FUN_140007b30(local_1188,&DAT_1403484e0,uVar13);
    puVar12 = (undefined4 *)FUN_140008910(uVar13,&DAT_1403484d8,3);
    local_1248 = *puVar12;
    uStack_1244 = puVar12[1];
    uStack_1240 = puVar12[2];
    uStack_123c = puVar12[3];
    local_1238 = puVar12[4];
    uStack_1234 = puVar12[5];
    uStack_1230 = puVar12[6];
    uStack_122c = puVar12[7];
    *(undefined8 *)(puVar12 + 4) = 0;
    *(undefined8 *)(puVar12 + 6) = 7;
    *(undefined2 *)puVar12 = 0;
    FUN_140007f40(local_11e8,local_1238,&local_1248,local_11c8);
    puVar12 = (undefined4 *)FUN_140008910(local_11e8,&DAT_1403484c0,2);
    local_1268 = *puVar12;
    uStack_1264 = puVar12[1];
    uStack_1260 = puVar12[2];
    uStack_125c = puVar12[3];
    local_1258 = puVar12[4];
    uStack_1254 = puVar12[5];
    uStack_1250 = puVar12[6];
    uStack_124c = puVar12[7];
    *(undefined8 *)(puVar12 + 4) = 0;
    *(undefined8 *)(puVar12 + 6) = 7;
    *(undefined2 *)puVar12 = 0;
    FUN_140007f40(local_1208,local_1258,&local_1268,local_11a8);
    puVar14 = (undefined8 *)FUN_140008910(local_1208,&DAT_140348514,2);
    local_1148._0_8_ = *puVar14;
    local_1148.Data4 = *(uchar (*) [8])(puVar14 + 1);
    local_1138 = *(undefined4 *)(puVar14 + 2);
    uStack_1134 = *(undefined4 *)((longlong)puVar14 + 0x14);
    uStack_1130 = *(undefined4 *)(puVar14 + 3);
    uStack_112c = *(undefined4 *)((longlong)puVar14 + 0x1c);
    puVar14[2] = 0;
    puVar14[3] = 7;
    *(undefined2 *)puVar14 = 0;
    FUN_140007f40(local_1228,local_1138,&local_1148,&local_12a8);
    puVar15 = (ulonglong *)FUN_140008910(local_1228,&DAT_1403484d0,3);
    uVar5 = *puVar15;
    uVar6 = puVar15[1];
    uVar7 = puVar15[2];
    uVar8 = puVar15[3];
    puVar15[2] = 0;
    puVar15[3] = 7;
    *(undefined2 *)puVar15 = 0;
    local_1288 = uVar5;
    plStack_1280 = (longlong *)uVar6;
    if (7 < uStack_10f8) {
      local_1278 = uVar7;
      uStack_1270 = uVar8;
      if (0xfff < uStack_10f8 * 2 + 2) {
        if (0x1f < (local_1110 - *(longlong *)(local_1110 + -8)) - 8) {
                    /* WARNING: Subroutine does not return */
          FUN_1402a2d34(*(longlong *)(local_1110 + -8),uStack_10f8 * 2 + 0x29);
        }
      }
      FUN_140004c40();
    }
    local_1278 = 0;
    uStack_1270 = 7;
    local_1288 = local_1288 & 0xffffffffffff0000;
    local_1110 = uVar5;
    uStack_1108 = uVar6;
    local_1100 = uVar7;
    uStack_10f8 = uVar8;
    FUN_140002a40(&local_1288);
    FUN_140002a40(local_1228);
    FUN_140002a40(&local_1148);
    FUN_140002a40(local_1208);
    FUN_140002a40(&local_1268);
    FUN_140002a40(local_11e8);
    FUN_140002a40(&local_1248);
    FUN_140002a40(local_1188);
    FUN_140002a40(local_1168);
    FUN_140002a40(local_11c8);
    FUN_140002a40(local_11a8);
    FUN_140002a40(&local_12a8);
    if (plVar3 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar3 + 1;
      lVar16 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar16 == 1) {
        (**(code **)*plVar3)(plVar3);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar10 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar10 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
    FUN_140002a40(&local_10e8);
    lVar16 = *(longlong *)(param_1 + 0x1b0);
    if (*(longlong *)(lVar16 + 0x100) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar16 + 0x100) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar3 = *(longlong **)(lVar16 + 0x100);
    local_1118 = *(undefined4 *)(*(longlong *)(lVar16 + 0xf8) + 0x28);
    if (plVar3 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar3 + 1;
      lVar16 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar16 == 1) {
        (**(code **)*plVar3)(plVar3);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar10 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar10 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
    local_10f0 = 0xffffffff;
    lVar16 = *(longlong *)(param_1 + 0x1a8);
    if (*(longlong *)(lVar16 + 0x188) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar16 + 0x188) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_1148._0_8_ = *(undefined8 *)(lVar16 + 0x180);
    auVar4 = *(uchar (*) [8])(lVar16 + 0x188);
    local_1148.Data4 = auVar4;
    FUN_140007970(local_ef8,&local_1148);
    local_ee8 = &local_1128;
    if (auVar4 != (uchar  [8])0x0) {
      LOCK();
      plVar3 = (longlong *)((longlong)auVar4 + 8);
      iVar10 = *(int *)plVar3;
      *(int *)plVar3 = *(int *)plVar3 + -1;
      UNLOCK();
      if (iVar10 == 1) {
        (*(code *)**(undefined8 **)auVar4)(auVar4);
        LOCK();
        piVar1 = (int *)((longlong)auVar4 + 0xc);
        iVar10 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar10 == 1) {
          (**(code **)(*(longlong *)auVar4 + 8))(auVar4);
        }
      }
    }
    lVar16 = FUN_1400ff748(local_10a8);
    if (lVar16 == 1) {
      HVar11 = CoCreateGuid(&local_1148);
      if (HVar11 == 0) {
        local_1128 = CONCAT17((undefined1)local_1148.Data3,
                              CONCAT16(local_1148.Data3._1_1_,
                                       CONCAT15((undefined1)local_1148.Data2,
                                                CONCAT14(local_1148.Data2._1_1_,
                                                         CONCAT13((undefined1)local_1148.Data1,
                                                                  CONCAT12(local_1148.Data1._1_1_,
                                                                           CONCAT11(local_1148.Data1
                                                                                    ._2_1_,
                                                  local_1148.Data1._3_1_)))))));
        auStack_1120[0] = local_1148.Data4[0];
        auStack_1120[1] = local_1148.Data4[1];
        auStack_1120[2] = local_1148.Data4[2];
        auStack_1120[3] = local_1148.Data4[3];
        auStack_1120[4] = local_1148.Data4[4];
        auStack_1120[5] = local_1148.Data4[5];
        auStack_1120[6] = local_1148.Data4[6];
        auStack_1120[7] = local_1148.Data4[7];
      }
      local_10e8 = local_1128;
      auStack_10e0[0] = auStack_1120[0];
      auStack_10e0[1] = auStack_1120[1];
      auStack_10e0[2] = auStack_1120[2];
      auStack_10e0[3] = auStack_1120[3];
      auStack_10e0[4] = auStack_1120[4];
      auStack_10e0[5] = auStack_1120[5];
      auStack_10e0[6] = auStack_1120[6];
      auStack_10e0[7] = auStack_1120[7];
      local_10d8 = local_1118;
      local_10d0 = (undefined4)local_1110;
      uStack_10cc = local_1110._4_4_;
      uStack_10c8 = (undefined4)uStack_1108;
      uStack_10c4 = uStack_1108._4_4_;
      local_10c0 = (undefined4)local_1100;
      uStack_10bc = local_1100._4_4_;
      uStack_10b8 = (undefined4)uStack_10f8;
      uStack_10b4 = uStack_10f8._4_4_;
      local_1100 = 0;
      uStack_10f8 = 7;
      local_1110 = local_1110 & 0xffffffffffff0000;
      local_10b0 = local_10f0;
      FUN_1400ca5b0(*(undefined8 *)(param_1 + 0x1a8),&local_10e8);
      lVar16 = *(longlong *)(*(longlong *)(param_1 + 0x1a8) + 0x180);
      SendMessageW(*(HWND *)(param_1 + 0x1f8),0x102f,
                   (longlong)
                   (int)(*(longlong *)(lVar16 + 0x3e0) - *(longlong *)(lVar16 + 0x3d8) >> 6),0);
      FUN_1401643b8(*(undefined8 *)(param_1 + 0x1a8),0,0x7002,0);
    }
    FUN_140002a40(&local_1110);
    FUN_14003a3b0(local_10a8);
  }
  return;
}


